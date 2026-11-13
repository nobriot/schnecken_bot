// Internal
use super::handle::GameHandle;
use super::message::GameMessage;
use lichess::api::LichessApi;
use lichess::traits::GameStreamHandler;
// External
use log::*;
use std::sync::{Arc, Mutex};

// -----------------------------------------------------------------------------
// Constants
const NUMBER_OF_SIMULTANEOUS_GAMES: usize = 4;

#[derive(Debug)]
pub struct BotGames {
  games: Arc<Mutex<Vec<Arc<GameHandle>>>>,
  api:   &'static LichessApi,
}

#[allow(dead_code)]
impl BotGames {
  /// Creates a new `BotGames` instance with a predefined capacity
  /// for simultaneous games.
  ///
  /// # Returns
  ///
  /// A new instance of `BotGames`.
  pub fn new(api: &'static LichessApi) -> Self {
    let games = Vec::with_capacity(NUMBER_OF_SIMULTANEOUS_GAMES);
    let games = Arc::new(Mutex::new(games));
    Self { games, api }
  }

  /// Checks if the current set of games has reached its capacity.
  pub fn is_full(&self) -> bool {
    let games = self.games.lock().unwrap();
    games.len() >= NUMBER_OF_SIMULTANEOUS_GAMES
  }

  /// Checks if we are playing
  pub fn is_empty(&self) -> bool {
    let games = self.games.lock().unwrap();
    games.is_empty()
  }

  /// Returns a count of games we're playing against other bots
  pub fn game_count_against_bots(&self) -> usize {
    let games = self.games.lock().unwrap();
    let mut count = 0;
    games.iter().for_each(|g| {
                  if g.against_bot() {
                    count += 1;
                  }
                });
    count
  }

  /// Number of ongoing games
  pub fn len(&self) -> usize {
    let games = self.games.lock().unwrap();
    games.len()
  }

  /// Checks if we are already playing against a given opponent
  pub fn is_playing_opponent(&self, opponent_id: &str) -> bool {
    let games = self.games.lock().unwrap();
    games.iter().any(|handle| handle.opponent_id == opponent_id)
  }

  /// Adds a new game to the set of games if there is capacity.
  ///
  /// # Arguments
  ///
  /// * `game` - A `lichess::types::GameStart` instance representing the game to be added.
  pub fn add(&self, game_handle: GameHandle) {
    let mut games = self.games.lock().unwrap();
    if games.len() >= NUMBER_OF_SIMULTANEOUS_GAMES {
      error!("Error: Cannot add more games. The set of games is full.");
      return;
    }

    // Start the game stream
    let api = self.api.clone();
    let handle = game_handle.clone();
    tokio::spawn(async move {
      let _ =
        api.stream_game_state_with_callback(&handle.id, &handle, GameHandle::game_stream_handler)
           .await;
    });

    games.push(Arc::new(game_handle));
  }

  /// Adds a game without starting its Lichess stream, for tests
  #[cfg(test)]
  pub fn add_without_stream(&self, game_handle: GameHandle) {
    self.games.lock().unwrap().push(Arc::new(game_handle));
  }

  /// Removes a game from the set of games based on the game ID.
  ///
  /// # Arguments
  ///
  /// * `game_id` - A string slice representing the ID of the game to be removed.
  pub fn remove(&self, game_id: &str) {
    let mut games = self.games.lock().unwrap();
    games.retain(|handle| {
           if handle.id != game_id {
             return true;
           }
           // The game may still be searching: stop it, it must not play anymore
           handle.mark_over();
           false
         });
  }

  /// Remove finished games from our list that we do not need anymore.
  pub fn purge(&mut self) {
    let mut games = self.games.lock().unwrap();
    games.retain(|handle| !handle.is_over());
  }

  /// Asks all the games to stop, because the program shuts down
  ///
  /// ### Arguments
  ///
  /// * `resign` - Resign the games, or leave them open on Lichess
  pub fn terminate_all(&self, resign: bool) {
    let message = || if resign { GameMessage::Terminate } else { GameMessage::Leave };
    let games = self.games.lock().unwrap();
    for handle in games.iter() {
      let _ = handle.tx.send(message());
    }
    drop(games);
    self.stop_searches();
  }

  /// Stops the ongoing searches of all the games, so that they process their
  /// messages right away
  pub fn stop_searches(&self) {
    let games = self.games.lock().unwrap();
    for handle in games.iter() {
      handle.engine_stop.stop();
    }
  }

  /// Checks if all the game loops are finished
  pub fn all_finished(&self) -> bool {
    let games = self.games.lock().unwrap();
    games.iter().all(|handle| handle.is_over())
  }

  /// Checks if any of the players we like is online and sends a challenge.
  pub fn on_game_update(&self, game_state: lichess::types::GameState, game_id: &str) {
    let handle = self.get_handle(game_id);
    if handle.is_none() {
      error!("Error: Cannot find game with ID {}", game_id);
      return;
    }
    let handle = handle.unwrap();
    let _ = handle.tx.send(GameMessage::Update(game_state));
  }

  /// Gets a game handle based on the game ID.
  pub fn get_handle(&self, game_id: &str) -> Option<Arc<GameHandle>> {
    let games = self.games.lock().unwrap();
    games.iter().find(|handle| handle.id == game_id).cloned()
  }
}
