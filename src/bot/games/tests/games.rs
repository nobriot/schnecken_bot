use crate::bot::games::games::BotGames;
use crate::bot::games::handle::GameHandle;
use crate::bot::games::message::GameMessage;
use chess::engine::Engine;
use lichess::api::LichessApi;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

/// Creates a handle for a game against an opponent, without a real game loop
/// or Lichess stream
fn handle(runtime: &tokio::runtime::Runtime, id: &str, opponent_is_bot: bool) -> GameHandle {
  let (tx, _rx) = mpsc::channel();
  GameHandle { tx,
               handle: Arc::new(runtime.spawn(async {})),
               id: id.to_string(),
               opponent_id: format!("opponent_{id}"),
               opponent_is_bot,
               engine_stop: Engine::new(false).stop_handle(),
               game_over: Arc::new(AtomicBool::new(false)) }
}

#[test]
fn test_game_count_against_bots() {
  let runtime = tokio::runtime::Runtime::new().unwrap();
  let api: &'static LichessApi = Box::leak(Box::new(LichessApi::with_scopes("token", None)));
  let games = BotGames::new(api);
  assert_eq!(0, games.game_count_against_bots());

  // Games against humans do not count
  games.add_without_stream(handle(&runtime, "human1", false));
  assert_eq!(0, games.game_count_against_bots());

  games.add_without_stream(handle(&runtime, "bot1", true));
  assert_eq!(1, games.game_count_against_bots());
  games.add_without_stream(handle(&runtime, "bot2", true));
  games.add_without_stream(handle(&runtime, "human2", false));
  assert_eq!(2, games.game_count_against_bots());
  assert_eq!(4, games.len());

  // Finished games do not count anymore
  games.remove("bot1");
  assert_eq!(1, games.game_count_against_bots());
  games.remove("human1");
  assert_eq!(1, games.game_count_against_bots());
  games.remove("bot2");
  assert_eq!(0, games.game_count_against_bots());
  assert_eq!(1, games.len());
}

#[test]
fn test_add_does_not_duplicate_games() {
  let runtime = tokio::runtime::Runtime::new().unwrap();
  let api: &'static LichessApi = Box::leak(Box::new(LichessApi::with_scopes("token", None)));
  let games = BotGames::new(api);

  // Lichess re-sends gameStart events for the ongoing games when our event
  // stream reconnects: we must not start the same game twice
  games.add_without_stream(handle(&runtime, "twice", true));
  games.add_without_stream(handle(&runtime, "twice", true));
  assert_eq!(1, games.len());
}

#[test]
fn test_remove_marks_the_game_over_and_wakes_the_game_loop() {
  let runtime = tokio::runtime::Runtime::new().unwrap();
  let api: &'static LichessApi = Box::leak(Box::new(LichessApi::with_scopes("token", None)));
  let games = BotGames::new(api);

  let (tx, rx) = mpsc::channel();
  let game_over = Arc::new(AtomicBool::new(false));
  games.add_without_stream(GameHandle { tx,
                                        handle: Arc::new(runtime.spawn(async {})),
                                        id: "ended".to_string(),
                                        opponent_id: "opponent".to_string(),
                                        opponent_is_bot: true,
                                        engine_stop: Engine::new(false).stop_handle(),
                                        game_over: game_over.clone() });

  games.remove("ended");
  assert_eq!(0, games.len());
  assert_eq!(0, games.game_count_against_bots());
  assert!(game_over.load(Ordering::Acquire), "the removed game must be marked over");
  // The game loop may be waiting for messages without knowing the game is
  // over: removing the game must wake it up so that it exits
  assert!(matches!(rx.recv_timeout(Duration::from_secs(1)), Ok(GameMessage::Leave)),
          "the removed game must receive a Leave message");
}

#[test]
fn test_tracked_games() {
  let runtime = tokio::runtime::Runtime::new().unwrap();
  let api: &'static LichessApi = Box::leak(Box::new(LichessApi::with_scopes("token", None)));
  let games = BotGames::new(api);

  assert!(games.tracked_games().is_empty());
  games.add_without_stream(handle(&runtime, "agame", false));
  assert_eq!(vec![("agame".to_string(), "opponent_agame".to_string())], games.tracked_games());
  games.remove("agame");
  assert!(games.tracked_games().is_empty());
}
