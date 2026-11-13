use crate::bot::games::games::BotGames;
use crate::bot::games::handle::GameHandle;
use chess::engine::Engine;
use lichess::api::LichessApi;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};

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
