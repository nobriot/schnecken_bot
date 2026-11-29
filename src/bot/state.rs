use super::games::game::Game;
use super::tournaments::JoinedArena;
use super::{matchmaking, schedule, scopes, tournaments};
use crate::bot::games::games::BotGames;
use crate::bot::games::handle::GameHandle;
use lichess::api::LichessApi;
use lichess::api::tournaments::JoinArenaError;
use lichess::error::LichessError;
use lichess::scopes::Scope;
use lichess::types::{ArenaTournament, Clock, GameStart, User};
// Other libraries from our repo
use log::*;
use rand::Rng;
use serde_json::Value as JsonValue;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::task::JoinHandle;

// -----------------------------------------------------------------------------
// Constants
const DEFAULT_USERNAME: &str = "schnecken_bot";
/// Minimum interval between two lookups of new opponents in the online bots
/// list, so that we do not spam bots we do not know with challenges.
const ONLINE_BOTS_LOOKUP_INTERVAL: Duration = Duration::from_secs(30 * 60);
/// How many online bots to fetch when looking for new opponents
const ONLINE_BOTS_TO_FETCH: usize = 200;
/// How long we stay quiet (no challenges sent) after Lichess rate limited us
const RATE_LIMIT_QUIET_PERIOD: Duration = Duration::from_secs(30 * 60);
/// Maximum time we wait for Lichess to accept a berserk before starting a game
const BERSERK_TIMEOUT: Duration = Duration::from_secs(3);
/// If other bots are much stronger than us with this margin, we don't play them
const MAX_BOT_RATING_OFFSET: usize = 600;
/// Maximum number of concurrent games with bots
pub const NUMBER_OF_SIMULTANEOUS_GAMES_WIH_BOTS: usize = 1;
/// Maximum number of games we start per day through direct challenges (in or
/// out): it caps the traffic we generate on Lichess. Tournament games do not
/// count. In-memory counter: it resets when the bot restarts.
pub const MAX_GAMES_PER_DAY: usize = 100;
/// How often we reconcile our list of ongoing games with Lichess, to remove
/// the games whose gameFinish event we missed
const GAMES_RECONCILE_INTERVAL: Duration = Duration::from_secs(60);
// -----------------------------------------------------------------------------
// Types

pub type BotStateRef = &'static BotState;

// -----------------------------------------------------------------------------
// Main BotState

pub struct BotState {
  /// Lichess API
  pub api:               &'static LichessApi,
  /// Cache of our lichess username
  username:              String,
  /// List of ongoing games
  games:                 BotGames,
  /// Timestamp of the last game we played or last sent challenge
  last_game:             Arc<Mutex<std::time::Instant>>,
  /// Bool value indicating if the bot should exit
  exit:                  Arc<Mutex<bool>>,
  /// Engine configuration from config file / CLI
  pub engine_config:     crate::config::EngineConfig,
  /// IDs of the users we follow on Lichess
  following:             Mutex<Vec<String>>,
  /// Last time we looked for new opponents in the online bots list
  last_bots_lookup:      Mutex<Option<Instant>>,
  /// True while we are sending challenges, so that we never run several
  /// challenge rounds in parallel
  challenging:           AtomicBool,
  /// Arena tournaments we joined, that are not over yet
  tournaments:           Mutex<Vec<JoinedArena>>,
  /// Ongoing tournament games, as (game ID, tournament ID)
  tournament_games:      Mutex<Vec<(String, String)>>,
  /// Games we started today through direct challenges, as
  /// (day index, count), see `MAX_GAMES_PER_DAY`
  challenge_games_today: Mutex<(u64, usize)>,
}

// We pass bot state references accross threads
unsafe impl Sync for BotState {}

impl BotState {
  /// Instantiates a new bot state, using a given api token for Lichess
  /// (to identify itself in the games, challenges, etc.)
  pub async fn new(api_token: &str, engine_config: crate::config::EngineConfig) -> BotStateRef {
    let api: &'static _ = Box::leak(Box::new(LichessApi::new(api_token).await));
    let bot_games = BotGames::new(api);

    // Find out our username with the API token:
    let mut username = String::from(DEFAULT_USERNAME);

    let account_info = api.get_profile().await;
    if let Ok(json) = account_info
       && let Some(id) = json["id"].as_str()
    {
      username = String::from(id);
    }

    let bot_state_ref: &'static _ =
      Box::leak(Box::new(BotState { api,
                                    username,
                                    games: bot_games,
                                    last_game: Arc::new(Mutex::new(std::time::Instant::now())),
                                    exit: Arc::new(Mutex::new(false)),
                                    engine_config,
                                    following: Mutex::new(Vec::new()),
                                    last_bots_lookup: Mutex::new(None),
                                    challenging: AtomicBool::new(false),
                                    tournaments: Mutex::new(Vec::new()),
                                    tournament_games: Mutex::new(Vec::new()),
                                    challenge_games_today: Mutex::new((0, 0)) }));
    bot_state_ref
  }

  /// Checks if the bot was configured to exit.
  pub fn should_exit(&self) -> bool {
    let exit = self.exit.lock().unwrap();
    *exit
  }

  /// Indicates the bot that it should stop and exit everything.
  pub fn request_exit(&self, resign: bool) {
    self.games.terminate_all(resign);
    let mut exit = self.exit.lock().unwrap();
    *exit = true;
  }

  /// Waits for the game loops to finish (e.g. after `request_exit`), so that
  /// their last requests (resign, chat) are sent before the program exits.
  ///
  /// ### Arguments
  ///
  /// * `timeout` - Maximum time to wait
  pub async fn wait_for_games(&self, timeout: Duration) {
    let start = Instant::now();
    while !self.games.all_finished() {
      // A game may have started a new search after we asked it to stop: stop
      // it again, it has to process the messages we sent it.
      self.games.stop_searches();
      if start.elapsed() > timeout {
        warn!("Games did not finish within {}s, exiting anyway", timeout.as_secs());
        return;
      }
      tokio::time::sleep(Duration::from_millis(100)).await;
    }
  }

  /// Update last_game time-stamp
  pub fn update_last_game_timestamp(&self) {
    let mut last_game = self.last_game.lock().unwrap();
    *last_game = std::time::Instant::now();
  }

  /// Get the bot started with its activity on Lichess
  /// Will spawn a thread handling incoming stream events.
  pub fn start(self: BotStateRef) {
    info!("Starting the Lichess bot... ");
    info!("Watch it at: https://lichess.org/@/{}", self.username);
    // Start streaming incoming events
    // Okay this is quite ugly, not sure how to do better :-D

    let bot_ref: BotStateRef = self;
    let handle = tokio::spawn(async move {
      bot_ref.api
             .stream_incoming_events_with_callback(bot_ref, Self::stream_incoming_events)
             .await
    });

    // Safeguard against disconnects / closing of the event stream.
    tokio::spawn(async { self.restart_incoming_streams(handle).await });

    // Clean up the list of users we follow
    tokio::spawn(async { self.update_following().await });

    // Start a thread that sends challenges with a given interval:
    tokio::spawn(async { self.send_challenges_with_interval(7200).await });

    // Periodically reconcile our list of ongoing games with Lichess, in case
    // we missed the end of a game (e.g. the event stream died)
    tokio::spawn(async { self.reconcile_games_with_interval().await });

    // Check the API token, then join and play tournaments
    tokio::spawn(async {
      if self.check_token_scopes() {
        self.manage_tournaments().await;
      }
    });
  }

  /// Checks that our API token has all the scopes we need, and logs an error
  /// explaining how to fix it otherwise.
  ///
  /// ### Returns
  ///
  /// True if we can join tournaments (also if we could not check the scopes)
  fn check_token_scopes(&self) -> bool {
    if let Some(granted) = self.api.granted_scopes() {
      for scope in scopes::missing_optional_scopes(granted) {
        warn!("The Lichess API token does not have the optional {} scope, used for {}",
              scope.scope, scope.used_for);
      }

      let missing = scopes::missing_scopes(granted);
      if !missing.is_empty() {
        error!("{}", scopes::missing_scopes_message(&missing));
      }
    }

    let can_join_tournaments = self.api.has_scope(Scope::TournamentWrite);
    if !can_join_tournaments {
      error!("Not joining tournaments without the {} scope", Scope::TournamentWrite);
    }
    can_join_tournaments
  }

  /// Joins the arena tournaments of our tournament team, and keeps asking
  /// Lichess to pair us while they are running (bots are not connected to the
  /// tournament page, so Lichess would not pair us otherwise). We do none of
  /// that during week-ends, when we only play humans.
  async fn manage_tournaments(&self) {
    let mut last_lookup: Option<Instant> = None;
    loop {
      // Do not join anything while we are leaving
      if self.should_exit() {
        return;
      }
      let now = schedule::now_ms();
      self.tournaments.lock().unwrap().retain(|joined| {
                                        let over = tournaments::is_over(&joined.arena, now);
                                        if over {
                                          info!("Tournament {} is over", joined.arena.full_name);
                                        }
                                        !over
                                      });

      // On week-ends, we leave the arena to the humans: we do not join new
      // tournaments and do not ask Lichess to pair us. Tournaments still
      // running from the week are kept: we never withdraw from one we joined.
      if schedule::is_weekend(now) {
        tokio::time::sleep(tournaments::PAIR_ME_REFRESH_INTERVAL).await;
        continue;
      }

      if last_lookup.is_none_or(|t| t.elapsed() >= tournaments::ARENA_LOOKUP_INTERVAL) {
        last_lookup = Some(Instant::now());
        self.join_new_tournaments().await;
      }

      // Lichess does not pair us while we play a game of that tournament, and
      // limits how often we can (re)join: only ask when we are available.
      let running: Vec<(String, Option<String>)> =
        self.tournaments
            .lock()
            .unwrap()
            .iter()
            .filter(|joined| tournaments::is_running(&joined.arena, now))
            .filter(|joined| !self.is_playing_tournament(&joined.arena.id))
            .map(|joined| (joined.arena.id.clone(), joined.team.clone()))
            .collect();
      for (id, team) in running {
        if self.games.is_full() {
          break;
        }
        let _ = self.api.join_arena(&id, true, team.as_deref()).await;
      }

      tokio::time::sleep(tournaments::PAIR_ME_REFRESH_INTERVAL).await;
    }
  }

  /// Looks up the arena tournaments of our tournament team, and joins the next
  /// upcoming ones, up to `MAX_JOINED_TOURNAMENTS` at once. We make at most
  /// `MAX_JOIN_ATTEMPTS` join requests, successful or not, as Lichess limits
  /// how many new tournaments we can join.
  async fn join_new_tournaments(&self) {
    let arenas = self.get_team_tournaments().await;

    let joined_ids: Vec<String> =
      self.tournaments.lock().unwrap().iter().map(|joined| joined.arena.id.clone()).collect();
    let mut joined_count = joined_ids.len();
    let mut attempts = 0;

    // Teams we are a member of, fetched only if we find a team battle
    let mut our_teams: Option<Vec<String>> = None;

    for arena in tournaments::tournaments_to_join(arenas, &joined_ids) {
      if joined_count >= tournaments::MAX_JOINED_TOURNAMENTS {
        debug!("Already registered to {joined_count} tournaments, not joining more for now");
        break;
      }
      if attempts >= tournaments::MAX_JOIN_ATTEMPTS {
        debug!("Tried to join {attempts} tournaments, not trying more until the next lookup");
        break;
      }

      let team = match &arena.team_battle {
        None => None,
        Some(battle) => {
          if our_teams.is_none() {
            our_teams = Some(self.api.get_user_teams(&self.username).await.unwrap_or_default());
          }
          let Some(team) =
            tournaments::pick_battle_team(&battle.teams, our_teams.as_deref().unwrap_or(&[]))
          else {
            info!("Not joining team battle {}: we are not a member of any of its teams ({})",
                  arena.full_name,
                  battle.teams.join(", "));
            continue;
          };
          Some(team)
        },
      };

      let running = tournaments::is_running(&arena, schedule::now_ms());
      attempts += 1;
      match self.api.join_arena(&arena.id, running, team.as_deref()).await {
        Ok(()) => {
          let kind = if team.is_some() { "team battle" } else { "tournament" };
          let for_team = team.as_ref().map(|t| format!(" for team {t}")).unwrap_or_default();
          info!("Joined {kind} {}{for_team} ({}+{}): https://lichess.org/tournament/{}",
                arena.full_name,
                arena.clock.limit as f32 / 60.0,
                arena.clock.increment,
                arena.id);
          self.tournaments.lock().unwrap().push(JoinedArena { arena, team });
          joined_count += 1;
        },
        Err(JoinArenaError::TooManyJoins) => {
          info!("Lichess limits how many new tournaments we can join (about 4 per hour, 15 per \
                 day). Will try to join {} again at the next lookup",
                arena.full_name);
          break;
        },
        Err(_) => {},
      }
    }
  }

  /// Gets the running and upcoming arena tournaments of our tournament team
  async fn get_team_tournaments(&self) -> Vec<ArenaTournament> {
    let mut arenas = Vec::new();
    for status in ["started", "created"] {
      match self.api.get_team_arenas(tournaments::TEAM_ID, status).await {
        Ok(found) => arenas.extend(found),
        Err(_) => {
          warn!("Could not get the {status} tournaments of the {} team", tournaments::TEAM_ID)
        },
      }
    }
    arenas
  }

  /// Checks if we are playing a game of a given tournament
  fn is_playing_tournament(&self, tournament_id: &str) -> bool {
    self.tournament_games.lock().unwrap().iter().any(|(_, id)| id == tournament_id)
  }

  /// Team we play for in a tournament we joined
  ///
  /// ### Returns
  ///
  /// None if we did not join the tournament, Some(None) if we joined it
  /// without a team (not a team battle).
  fn joined_tournament_team(&self, tournament_id: &str) -> Option<Option<String>> {
    self.tournaments
        .lock()
        .unwrap()
        .iter()
        .find(|joined| joined.arena.id == tournament_id)
        .map(|joined| joined.team.clone())
  }

  /// Checks if one of the tournaments we joined is running or starts soon, in
  /// which case we keep ourselves available for it.
  pub fn in_tournament(&self) -> bool {
    let now = schedule::now_ms();
    self.tournaments
        .lock()
        .unwrap()
        .iter()
        .any(|joined| tournaments::is_active(&joined.arena, now))
  }

  /// Checks if the stream_incoming_events has died and restarts it if that's
  /// the case.
  ///
  /// ### Arguments
  ///
  /// * `handle` Thread handle that is supported to stream incoming streams
  /// * `bot`    Reference to the bot, so that we can use the API
  async fn restart_incoming_streams(self: BotStateRef,
                                    mut handle: JoinHandle<Result<(), LichessError>>) {
    // Start streaming incoming events again if it stopped
    loop {
      tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;

      // Check if the thread has finished executing
      if handle.is_finished() {
        warn!("Event stream died! Restarting it");
        // The thread has finished, restart it
        handle = tokio::spawn(async {
          self.api
              .stream_incoming_events_with_callback(self, BotState::stream_incoming_events)
              .await
        });
        // Lichess re-sends us the gameStart events of the ongoing games, but
        // not the gameFinish events of the games that ended while the stream
        // was down: reconcile now to not keep playing phantom games.
        self.reconcile_games().await;
      } else if !self.api.is_online(&self.username).await {
        // The thread rarely dies, however, sometimes the HTTP stream stops and
        // we do not receive chunks anymore. Look up if the bot appears
        // offline, and if so, restart the incoming event stream
        warn!("Bot seems offline, restarting event stream");
        handle.abort(); // This will trigger the is_finished() to be to true at
        // the next iteration.
      }
    }
  }

  async fn send_challenges_with_interval(self: BotStateRef, interval: u64) {
    loop {
      // Don't try too agressively to send challenges, if it did not work.
      // (opponent refused, or we're rate limited)
      tokio::time::sleep(tokio::time::Duration::from_secs(interval)).await;

      if !self.games.is_empty() {
        let mut last_game = self.last_game.lock().unwrap();
        *last_game = std::time::Instant::now();
        continue;
      }

      // Check if we have not played in a while, and if not, send a challenge
      let mut last_game = self.last_game.lock().unwrap();
      if last_game.elapsed().as_secs() > interval {
        info!("Let's challenge somebody");
        let bot_ref: BotStateRef = self;
        tokio::spawn(async move { bot_ref.challenge_somebody().await });

        // Prevent challenging again by pretending last_game we just played.
        *last_game = std::time::Instant::now();
      }
    }
  }

  //----------------------------------------------------------------------------
  // Stream handlers

  /// Handles incoming gameStart events
  ///
  /// ### Arguments
  ///
  /// * `json_value` - JSON payload received in the HTTP stream.
  fn on_game_start(self: BotStateRef, game: GameStart) {
    // Update the last game time-stamp
    self.update_last_game_timestamp();

    if let Some(tournament_id) = &game.tournament_id {
      self.tournament_games.lock().unwrap().push((game.game_id.clone(), tournament_id.clone()));
    }

    if !tournaments::should_berserk(&game) {
      self.start_game(game);
      return;
    }

    // Berserk before starting the game, so that it happens before our first
    // move. Do not wait too long though, our clock may be ticking.
    tokio::spawn(async move {
      info!("Going berserk against {} ({} vs {})",
            game.opponent.username,
            game.rating.unwrap_or_default(),
            game.opponent.rating);
      if tokio::time::timeout(BERSERK_TIMEOUT, self.api.berserk_game(&game.game_id)).await.is_err()
      {
        warn!("Lichess did not answer our berserk in time, starting the game anyway");
      }
      self.start_game(game);
    });
  }

  /// Creates a game handle and starts the game
  fn start_game(&self, game: GameStart) {
    // Lichess re-sends gameStart events for the ongoing games when our event
    // stream reconnects: we are already playing those, with our own engine
    if self.games.get_handle(&game.game_id).is_some() {
      info!("Already playing game {}, not starting it again", game.game_id);
      return;
    }
    // Count direct-challenge games toward our daily cap: tournament games
    // stay exempt.
    if game.tournament_id.is_none() {
      self.count_challenge_game();
    }
    let game_handle: GameHandle = Game::new(game, self.api, &self.engine_config, &self.username);
    self.games.add(game_handle);
  }

  /// Number of games we started today through direct challenges (in or out),
  /// resetting the counter when the UTC day changes
  fn challenge_games_today(&self) -> usize {
    let today = schedule::day_index(schedule::now_ms());
    let mut daily = self.challenge_games_today.lock().unwrap();
    if daily.0 != today {
      *daily = (today, 0);
    }
    daily.1
  }

  /// Records a game started through a direct challenge (in or out)
  fn count_challenge_game(&self) {
    let today = schedule::day_index(schedule::now_ms());
    let mut daily = self.challenge_games_today.lock().unwrap();
    if daily.0 != today {
      *daily = (today, 0);
    }
    daily.1 += 1;
  }

  /// Checks if we reached the daily cap of direct-challenge games
  fn daily_challenge_cap_reached(&self) -> bool {
    self.challenge_games_today() >= MAX_GAMES_PER_DAY
  }

  /// Periodically reconciles our list of ongoing games with Lichess
  async fn reconcile_games_with_interval(self: BotStateRef) {
    loop {
      tokio::time::sleep(GAMES_RECONCILE_INTERVAL).await;
      if self.should_exit() {
        return;
      }
      self.reconcile_games().await;
    }
  }

  /// Removes the games we are tracking that Lichess does not report as
  /// ongoing anymore.
  ///
  /// Lichess does not resend the gameFinish events of the games that ended
  /// while our event stream was down (it only resends gameStart for the
  /// ongoing games). Without this, a game that ended would stay in our list
  /// forever, and we would refuse to play new games against bots.
  async fn reconcile_games(self: BotStateRef) {
    let Ok(json) = self.api.get_ongoing_games().await else {
      warn!("Could not get our ongoing games from Lichess, not reconciling our games now");
      return;
    };
    let Some(playing) = json["nowPlaying"].as_array() else {
      warn!("Unexpected answer from the account/playing endpoint, not reconciling our games now");
      return;
    };
    // A handful of ongoing games at most: a linear scan beats pulling in a
    // set type here.
    let ongoing: Vec<&str> = playing.iter().filter_map(|game| game["gameId"].as_str()).collect();

    for (game_id, opponent_id) in self.games.tracked_games() {
      if ongoing.contains(&game_id.as_str()) {
        continue;
      }
      warn!("We are still tracking game {game_id}, but Lichess says it is not ongoing anymore: \
             we missed its gameFinish event, removing it");
      let tournament_id = self.tournament_game_of(&game_id);
      self.remove_game(&game_id, tournament_id, Some(opponent_id));
    }
  }

  /// The tournament a game belongs to, if we recorded it as a tournament game
  fn tournament_game_of(&self, game_id: &str) -> Option<String> {
    self.tournament_games
        .lock()
        .unwrap()
        .iter()
        .find(|(id, _)| id == game_id)
        .map(|(_, tournament_id)| tournament_id.clone())
  }

  /// Handles incoming gameFinish events
  ///
  /// ### Arguments
  ///
  /// * `json_value` - JSON payload received in the HTTP stream.
  fn on_game_end(self: BotStateRef, game: lichess::types::GameStart) {
    // Update the last game time-stamp
    self.update_last_game_timestamp();
    self.remove_game(&game.game_id, game.tournament_id, Some(game.opponent.id));
  }

  /// Removes a game from our list of ongoing games.
  ///
  /// If it was a tournament game, asks for the next tournament pairing right
  /// away. If we know the opponent, checks if we would like to follow them.
  ///
  /// ### Arguments
  ///
  /// * `game_id`      - ID of the game that ended
  /// * `tournament_id`- Tournament the game belongs to, if any
  /// * `opponent_id`  - Opponent user ID, if known
  fn remove_game(self: BotStateRef,
                 game_id: &str,
                 tournament_id: Option<String>,
                 opponent_id: Option<String>) {
    // Remove the game from the list of games
    self.games.remove(game_id);
    self.tournament_games.lock().unwrap().retain(|(id, _)| id.as_str() != game_id);

    // Ask for the next tournament pairing right away. Not during week-ends:
    // a game of a weekday tournament may end after midnight on Saturday.
    if let Some(tournament_id) = tournament_id
       && let Some(team) = self.joined_tournament_team(&tournament_id)
       && !schedule::is_weekend(schedule::now_ms())
    {
      tokio::spawn(async move { self.api.join_arena(&tournament_id, true, team.as_deref()).await });
    }

    // Check if this opponent is somebody we would like to follow
    if let Some(opponent_id) = opponent_id {
      tokio::spawn(async move { self.consider_following(&opponent_id).await });
    }
  }

  /// Handles incoming gameStart events
  ///
  /// ### Arguments
  ///
  /// * `challenge` - Challenge object received from Lichess.
  async fn on_incoming_challenge(self: BotStateRef, challenge: lichess::types::Challenge) {
    // Check if it is a challenge generated by us.
    if challenge.challenger.id == self.username.as_str() {
      debug!("Ignoring notification of our own challenge");
      return;
    }

    let challenger_is_bot = challenge.challenger.title.as_deref() == Some("BOT");

    // We played enough games today: come back tomorrow. Tournament games are
    // not capped, we stay available for them.
    if challenger_is_bot && self.daily_challenge_cap_reached() {
      info!("Declining challenge from {}, we already played our {} games today",
            challenge.challenger.name, MAX_GAMES_PER_DAY);
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_LATER).await
      });
      return;
    }

    // On week-ends we only play humans: bots can come back on a weekday.
    if challenger_is_bot && schedule::is_weekend(schedule::now_ms()) {
      info!("Declining challenge from {}, it is the week-end and we only play humans",
            challenge.challenger.name);
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_LATER).await
      });
      return;
    }

    // Keep ourselves available for tournament games: no games against other
    // bots while a tournament is running. Humans are still welcome.
    if self.in_tournament() && challenger_is_bot {
      info!("Declining challenge from {}, we are playing a tournament",
            challenge.challenger.name);
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_LATER).await
      });
      return;
    }

    debug!("Incoming challenge : {:?}", challenge);

    // Crosstable of the games we already played together, if any
    let crosstable =
      self.api.get_crosstable(self.username.as_str(), &challenge.challenger.id, false).await;
    let history = match crosstable {
      Some(crosstable) => format!("{} - {} vs {} - {} over {} games",
                                  self.username.as_str(),
                                  crosstable.user_1_score,
                                  crosstable.user_2_score,
                                  challenge.challenger.id,
                                  crosstable.games),
      None => String::new(),
    };
    info!("{} would like to play with us! Challenge {} (rated {}{history})",
          challenge.challenger.name, challenge.id, challenge.challenger.rating);

    // We do not play non-standard for now
    if challenge.variant.key != lichess::types::VariantKey::Standard {
      info!("Ignoring challenge for variant {:?}. We play only standard for now.",
            challenge.variant);

      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_VARIANT).await
      });
      return;
    }

    // If we play other bots, it should be rated
    if !challenge.rated && challenger_is_bot {
      info!("Ignoring casual challenge from another bot {:?}. We play only rated here.",
            challenge.challenger);
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_RATED).await
      });
      return;
    }

    // If the bot is too strong, we don't play it either
    if challenger_is_bot
       && challenge.challenger.rating > challenge.destination_user.rating + MAX_BOT_RATING_OFFSET
    {
      info!("Ignoring challenge from bot {:?}. They are too strong {} and our rating is {}.",
            challenge.challenger, challenge.challenger.rating, challenge.destination_user.rating);
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_GENERIC).await
      });
      return;
    }

    // We do not play infinitely long games either
    if challenge.time_control.control_type != lichess::types::TimeControlType::Clock {
      info!("Ignoring non-real-time challenge.");
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_TIME_CONTROL).await
      });
      return;
    }

    // Do not accept if we are already playing this opponent
    if self.games.is_playing_opponent(&challenge.challenger.id) {
      info!("Declining challenge from {} — already playing them", challenge.challenger.name);
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_LATER).await
      });
      return;
    }

    // Do not accept to play more than X bots simultaneously. Humans are still
    // welcome.
    let bot_games_count = self.games.game_count_against_bots();
    if matchmaking::bot_game_cap_reached(challenger_is_bot,
                                         bot_games_count,
                                         NUMBER_OF_SIMULTANEOUS_GAMES_WIH_BOTS)
    {
      info!("Declining challenge from {} — already playing {} game(s) against bots",
            challenge.challenger.name, bot_games_count);
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_LATER).await
      });
      return;
    }

    // Do not accept we are playing at capacity
    if self.games.is_full() {
      info!("Ignoring challenge as we are already playing too many games");
      tokio::spawn(async move {
        self.api.decline_challenge(&challenge.id, lichess::types::DECLINE_LATER).await
      });
      return;
    }

    // Else we just accept.
    tokio::spawn(async move { self.api.accept_challenge(&challenge.id).await });
  }

  // ------------------------
  // Others

  /// Challenges another bot: one of the bots we follow if any is available
  /// (preferably with a similar rating), else from time to time a new bot
  /// with a similar rating from the list of online bots.
  /// We never challenge humans.
  ///
  /// Does nothing if we are playing a tournament, during week-ends (we only
  /// play humans then), if we are already sending challenges, or if Lichess
  /// rate limited us recently: we stay quiet until the rate limit clears.
  pub async fn challenge_somebody(&self) {
    if self.api.rate_limited_within(RATE_LIMIT_QUIET_PERIOD) {
      info!("Rate limited by Lichess recently, not sending challenges for now");
      return;
    }
    if self.daily_challenge_cap_reached() {
      info!("We already played our {} games today, not sending challenges",
            MAX_GAMES_PER_DAY);
      return;
    }
    if self.in_tournament() {
      info!("Playing a tournament, not sending challenges");
      return;
    }
    if schedule::is_weekend(schedule::now_ms()) {
      info!("Week-end: we only play humans, not challenging any bot");
      return;
    }
    if self.challenging.swap(true, Ordering::AcqRel) {
      debug!("Already sending challenges, not starting another round");
      return;
    }
    self.send_challenges().await;
    self.challenging.store(false, Ordering::Release);
  }

  /// Picks opponents and sends challenges, see `challenge_somebody`
  async fn send_challenges(&self) {
    let clock_setting = rand::rng().random_range(0..40);
    let clock: Clock = match clock_setting {
      0..=15 => Clock { initial:   60,
                        increment: 0,
                        totaltime: None, },
      16..=35 => Clock { initial:   180,
                         increment: 0,
                         totaltime: None, },
      _ => Clock { initial:   600,
                   increment: 0,
                   totaltime: None, },
    };
    let speed = matchmaking::speed_for_clock(&clock);

    let Some(us) = self.get_our_user().await else {
      warn!("Could not get our own profile, not sending challenges");
      return;
    };
    let Some(our_rating) = us.rating(speed) else {
      warn!("We have no {speed:?} rating, not sending challenges");
      return;
    };

    // First, try the bots we follow
    let following = match self.api.get_following().await {
      Ok(following) => following,
      Err(_) => {
        warn!("Could not get the list of users we follow");
        Vec::new()
      },
    };
    self.set_following(&following);

    let followed_bots: Vec<User> =
      following.into_iter()
               .filter(|user| matchmaking::is_challengeable_bot(&us, user))
               .collect();
    let candidates = self.available_bots(followed_bots).await;
    if self.challenge_one_of(candidates, our_rating, &clock).await {
      return;
    }

    // None of them is available, look for new opponents once in a while
    {
      let mut last_lookup = self.last_bots_lookup.lock().unwrap();
      if last_lookup.is_some_and(|t| t.elapsed() < ONLINE_BOTS_LOOKUP_INTERVAL) {
        debug!("None of the bots we follow is available. Not looking for new opponents yet");
        return;
      }
      *last_lookup = Some(Instant::now());
    }

    info!("None of the bots we follow is available, looking for new opponents online");
    let online_bots = match self.api.get_online_bots(ONLINE_BOTS_TO_FETCH).await {
      Ok(bots) => bots,
      Err(_) => {
        warn!("Could not get the list of online bots");
        return;
      },
    };
    let following = self.following.lock().unwrap().clone();
    let new_opponents = matchmaking::select_new_opponents(&us, online_bots, &following, speed);
    let candidates = self.available_bots(new_opponents).await;
    if !self.challenge_one_of(candidates, our_rating, &clock).await {
      info!("Could not find any bot to challenge");
    }
  }

  /// Keeps the bots that are online and not already playing
  async fn available_bots(&self, bots: Vec<User>) -> Vec<User> {
    if bots.is_empty() {
      return bots;
    }
    let ids: Vec<&str> = bots.iter().map(|bot| bot.id.as_str()).collect();
    let Ok(statuses) = self.api.get_users_status(&ids).await else {
      warn!("Could not get the status of the bots");
      return Vec::new();
    };

    bots.into_iter()
        .filter(|bot| {
          statuses.iter().any(|s| s.id.eq_ignore_ascii_case(&bot.id) && s.online && !s.playing)
        })
        .collect()
  }

  /// Tries to challenge one of the candidates, closest rating first.
  ///
  /// ### Returns
  ///
  /// True if a challenge was sent
  async fn challenge_one_of(&self, candidates: Vec<User>, our_rating: u32, clock: &Clock) -> bool {
    let speed = matchmaking::speed_for_clock(clock);
    for bot in matchmaking::challenge_order(candidates, our_rating, speed) {
      // Should never happen, candidates are filtered, but we really do not want
      // to spam humans
      if !bot.is_bot() {
        warn!("Refusing to challenge {}, not a bot", bot.username);
        continue;
      }
      info!("Challenging {} ({:?} rating {:?}, we have {our_rating})",
            bot.username,
            speed,
            bot.rating(speed));
      if self.api.send_challenge(&bot.id, clock).await.is_ok() {
        return true;
      }
      info!("Error sending a challenge to {}", bot.username);
      if self.api.rate_limited_within(RATE_LIMIT_QUIET_PERIOD) {
        info!("Rate limited by Lichess, not challenging anybody else for now");
        return false;
      }
    }
    false
  }

  /// Gets our own user information (ratings, etc.)
  async fn get_our_user(&self) -> Option<User> {
    let json = self.api.get_profile().await.ok()?;
    serde_json::from_value::<User>(json).ok()
  }

  /// Saves the list of IDs of the users we follow
  fn set_following(&self, users: &[User]) {
    *self.following.lock().unwrap() = users.iter().map(|user| user.id.clone()).collect();
  }

  /// Checks if we are following a user
  fn is_following(&self, user_id: &str) -> bool {
    self.following.lock().unwrap().iter().any(|id| id.eq_ignore_ascii_case(user_id))
  }

  /// Cleans up the list of users we follow: unfollows bots whose rating is too
  /// far from ours (never humans), and makes sure we follow the users we
  /// always want to follow.
  async fn update_following(&self) {
    let (Some(us), Ok(following)) = (self.get_our_user().await, self.api.get_following().await)
    else {
      warn!("Could not get our profile or the users we follow. Skipping follow list cleanup");
      return;
    };
    info!("We are following {} users", following.len());

    let mut kept = Vec::new();
    for user in following {
      if matchmaking::should_unfollow(&us, &user) {
        info!("Unfollowing {}, rating too different from ours", user.username);
        if self.api.unfollow_user(&user.id).await.is_ok() {
          continue;
        }
      }
      kept.push(user);
    }
    self.set_following(&kept);

    for user_id in matchmaking::ALWAYS_FOLLOW {
      if !self.is_following(user_id) && self.api.follow_user(user_id).await.is_ok() {
        self.following.lock().unwrap().push(user_id.to_string());
      }
    }
  }

  /// Starts following an opponent if we played many games together and have a
  /// similar rating.
  async fn consider_following(&self, opponent_id: &str) {
    if opponent_id.eq_ignore_ascii_case(&self.username) || self.is_following(opponent_id) {
      return;
    }

    let Some(crosstable) = self.api.get_crosstable(&self.username, opponent_id, false).await else {
      return;
    };
    if crosstable.games <= matchmaking::FOLLOW_MIN_GAMES {
      return;
    }

    let (Some(us), Ok(opponent)) =
      (self.get_our_user().await, self.api.get_user(opponent_id).await)
    else {
      return;
    };
    if matchmaking::should_follow(&us, &opponent, crosstable.games) {
      info!("Following {} ({} games played together)", opponent.username, crosstable.games);
      if self.api.follow_user(&opponent.id).await.is_ok() {
        self.following.lock().unwrap().push(opponent.id);
      }
    }
  }

  pub fn stream_incoming_events(self: BotStateRef, json_value: JsonValue) {
    if json_value["type"].as_str().is_none() {
      error!("No type for incoming stream event. JSON: {json_value}");

      if let Some(error) = json_value["error"].as_str()
         && error.contains("token")
      {
        error!("Token error. Exiting the bot.");
        self.request_exit(true);
      }
      return;
    }

    debug!("Event Stream payload: \n{}", json_value);

    match json_value["type"].as_str().unwrap() {
      "gameStart" => {
        let result: Result<lichess::types::GameStart, serde_json::Error> =
          serde_json::from_value(json_value["game"].clone());
        if let Err(error) = result {
          warn!("Error deserializing GameStart event data !! {:?}", error);
          println!("JSON object: {}", json_value["game"]);
        } else {
          let game_start = result.unwrap();
          // debug!("Parsed data: {:?}", game_start);
          info!("New game Started! ID: {}", game_start.game_id);
          self.on_game_start(game_start);
        }
      },
      "gameFinish" => {
        let result: Result<lichess::types::GameStart, serde_json::Error> =
          serde_json::from_value(json_value["game"].clone());
        if let Err(error) = result {
          warn!("Error deserializing gameFinish event data !! {:?}", error);
          warn!("JSON object: {}", json_value["game"]);
        } else {
          let game_end = result.unwrap();
          info!("Game {} finished", game_end.game_id);
          // debug!("Parsed data: {:?}", game_end);
          self.on_game_end(game_end);
        }
      },
      "challenge" => {
        let result: Result<lichess::types::Challenge, serde_json::Error> =
          serde_json::from_value(json_value["challenge"].clone());
        if let Err(error) = result {
          warn!("Error deserializing Challenge event data !! {:?}", error);
          warn!("JSON object: {}", json_value["challenge"]);
        } else {
          let bot_ref: BotStateRef = self;
          tokio::spawn(async move { bot_ref.on_incoming_challenge(result.unwrap()).await });
        }
      },
      "challengeCanceled" => {
        // Only an incoming challenge that we did not answer yet is news: the
        // challenger gave up on us. Our own challenges get cancelled when
        // their deadline passes unanswered, which is not worth an info log.
        let result: Result<lichess::types::Challenge, serde_json::Error> =
          serde_json::from_value(json_value["challenge"].clone());
        match result {
          Ok(challenge) if challenge.destination_user.id == self.username.as_str() => {
            info!("{} cancelled their challenge {}, before we could answer",
                  challenge.challenger.name, challenge.id);
          },
          Ok(challenge) => {
            debug!("Our challenge {} to {} was cancelled",
                   challenge.id, challenge.destination_user.name);
          },
          Err(error) => {
            warn!("Error deserializing challengeCanceled event data !! {:?}", error);
            warn!("JSON object: {}", json_value["challenge"]);
          },
        }
      },
      "challengeDeclined" => {
        // Challenges we decline ourselves are logged in
        // `on_incoming_challenge`: only report our challenges that the
        // opponent declined.
        let result: Result<lichess::types::Challenge, serde_json::Error> =
          serde_json::from_value(json_value["challenge"].clone());
        match result {
          Ok(challenge) if challenge.challenger.id == self.username.as_str() => {
            info!("{} declined our challenge {}", challenge.destination_user.name, challenge.id);
          },
          Ok(challenge) => {
            debug!("Challenge {} from {} was declined on our side",
                   challenge.id, challenge.challenger.name);
          },
          Err(error) => {
            warn!("Error deserializing challengeDeclined event data !! {:?}", error);
            warn!("JSON object: {}", json_value["challenge"]);
          },
        }
      },
      other => {
        // Ignore other events
        warn!("Received unknown streaming event: {}", other);
      },
    }
  }
}
