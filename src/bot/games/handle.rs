use super::message::GameMessage;
use chess::engine::EngineStopHandle;
use lichess::traits::GameStreamHandler;
use log::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};

type Handle = tokio::task::JoinHandle<()>;

#[derive(Debug, Clone)]
pub struct GameHandle {
  /// Channel to send messages to the game
  pub tx:              mpsc::Sender<GameMessage>,
  /// Handle to the game thread
  pub handle:          Arc<Handle>,
  /// Lichess Game ID
  pub id:              String,
  /// Opponent's Lichess user ID
  pub opponent_id:     String,
  /// Is the opponent a bot
  pub opponent_is_bot: bool,
  // TODO: Make that private? we should have a method for setting stop on the engine
  /// Stops the search of the game engine
  pub engine_stop:     EngineStopHandle,
  // TODO: Make that private? we should have a method for setting the game_over
  /// Set as soon as we know the game is over, shared with the game loop
  pub game_over:       Arc<AtomicBool>,
}

#[allow(dead_code)]
impl GameHandle {
  /// Resigns an ongoing game
  pub fn resign(&self) {
    let _ = self.tx.send(GameMessage::Resign);
  }

  /// Check if the game is over
  pub fn is_over(&self) -> bool {
    self.handle.is_finished()
  }

  /// Marks the game as over and stops the ongoing search, so that the game
  /// loop does not play a move in a finished game
  pub fn mark_over(&self) {
    self.game_over.store(true, Ordering::Release);
    self.engine_stop.stop();
  }

  pub fn against_bot(&self) -> bool {
    self.opponent_is_bot
  }
}

impl GameStreamHandler for GameHandle {
  fn game_stream_handler(&self, json_value: serde_json::Value, game_id: String) {
    debug!("GameStreamHandler called with game_id: {}, value : {}", game_id, json_value);

    debug!("Incoming stream event for Game ID {game_id}");

    if json_value["type"].as_str().is_none() {
      error!("No type for incoming stream event. JSON: {json_value}");

      if let Some(error) = json_value["error"].as_str()
         && error.contains("token")
      {
        error!("Token error. Exiting the thread.");
        self.handle.abort();
      }
      return;
    }

    debug!("Game Stream payload: \n{}", json_value);

    match json_value["type"].as_str().unwrap() {
      "gameFull" => {
        debug!("Full game state!");

        let game_full: Result<lichess::types::GameFull, serde_json::Error> =
          serde_json::from_value(json_value.clone());
        if let Err(error) = game_full {
          warn!("Error deserializing GameState data !! {:?}", error);
        } else {
          let game_full = game_full.unwrap();
          debug!("Parsed data: {:?}", game_full);
          if game_full.state.status != lichess::types::GameStatus::Started {
            self.mark_over();
          }

          let _ = self.tx.send(GameMessage::Full(game_full));
        }
      },

      "gameState" => {
        // debug!("Game state update received: {}", json_value);
        let result: Result<lichess::types::GameState, serde_json::Error> =
          serde_json::from_value(json_value);
        if let Err(error) = result {
          warn!("Error deserializing GameState data !! {:?}", error);
        } else {
          let game_state = result.unwrap();
          if game_state.status != lichess::types::GameStatus::Started {
            self.mark_over();
          }
          let _ = self.tx.send(GameMessage::Update(game_state));
        }
      },

      "chatLine" => {
        let result: Result<lichess::types::ChatMessage, serde_json::Error> =
          serde_json::from_value(json_value);
        match result {
          Ok(message) => {
            debug!("Received a message on game ID {} - {:?}", game_id.as_str(), message);
            let _ = self.tx.send(GameMessage::ChatMessage(message));
          },
          Err(e) => {
            warn!("Error deserializing ChatLine data !! {:?}", e);
          },
        }
      },

      "opponentGone" => {
        let gone = json_value["gone"].as_bool().unwrap_or(false);
        if gone {
          info!("Opponent gone! We'll just claim victory as soon as possible!");
          if let Some(timeout) = json_value["claimWinInSeconds"].as_u64() {
            let _ = self.tx.send(GameMessage::OpponentGone(Some(timeout)));
          }
        } else {
          let _ = self.tx.send(GameMessage::OpponentGone(None));
          info!("Opponent is back!");
        }
      },
      other => {
        // Ignore other events
        warn!("Received unknown streaming game state: {}", other);
        warn!("{}", json_value);
      },
    }
    // debug!("JSON: {}", json_value);
  }
}
