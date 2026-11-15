// External crates
use anyhow::Result;
use clap::Parser;
use log::*;
use std::io;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::time::{Duration, interval};

// Local modules
mod args;
mod bot;
mod config;
mod logger;
mod tee_writer;

// Main function
fn main() {
  let cli = args::Args::parse();
  logger::init_logger(cli.log_level, cli.log_file.as_deref());
  let api_token = match config::resolve_token(cli.api_token) {
    Ok(token) => token,
    Err(e) => {
      error!("Failed to resolve API token: {e}");
      std::process::exit(1);
    },
  };

  let mut engine_config = config::load_engine_config();
  if let Some(size) = cli.cache_table_size {
    engine_config.cache_table_size = size;
  }
  if let Some(style) = cli.play_style {
    engine_config.play_style = Some(style);
  }
  info!("Engine config: {engine_config:?}");

  let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();

  match rt.block_on(main_loop(&api_token, engine_config)) {
    Ok(_) => info!("Exiting successfully."),
    Err(_) => error!("An error occurred"),
  };

  // Do not wait for the games that did not finish in time: dropping the
  // runtime would wait for their threads, which then fail (and abort) on their
  // next request to Lichess.
  rt.shutdown_background();
}

async fn main_loop(api_token: &str, engine_config: config::EngineConfig) -> Result<()> {
  // Starts the bot, it will stream incoming events
  let schnecken_bot = bot::state::BotState::new(api_token, engine_config).await;
  schnecken_bot.start();

  let mut commands = spawn_stdin_reader();
  let mut stdin_open = true;
  let mut sigterm = signal(SignalKind::terminate())?;
  let mut exit_check = interval(Duration::from_millis(200));

  loop {
    use bot::commands::BotCommands;
    tokio::select! {
      // Commands typed on stdin. Once it is closed (e.g. running as a service), stop polling it.
      command = commands.recv(), if stdin_open => match command {
        Some(command) => schnecken_bot.execute_command(&command),
        None => {
          info!("stdin closed, commands are disabled");
          stdin_open = false;
        },
      },
      // Stopping the service behaves like the exit command: the games keep running
      _ = sigterm.recv() => {
        info!("Received SIGTERM, exiting and leaving the games running");
        schnecken_bot.request_exit(false);
      },
      _ = tokio::signal::ctrl_c() => {
        info!("Received Ctrl-C, exiting and leaving the games running");
        schnecken_bot.request_exit(false);
      },
      _ = exit_check.tick() => {},
    }

    if schnecken_bot.should_exit() {
      info!("Exiting the Lichess bot... ");
      break;
    }
  }

  // Let the games send their last requests (resign, chat) while the runtime is
  // still alive: once it shuts down, new HTTP requests fail.
  schnecken_bot.wait_for_games(Duration::from_secs(15)).await;

  // End the main loop.
  Ok(())
}

/// Reads the lines from stdin on a dedicated thread (reading is blocking) and
/// sends them over the returned channel, which closes when stdin does.
fn spawn_stdin_reader() -> UnboundedReceiver<String> {
  let (sender, receiver) = unbounded_channel();
  std::thread::spawn(move || {
    for line in io::stdin().lines() {
      let Ok(line) = line else {
        break;
      };
      if sender.send(line.trim().to_string()).is_err() {
        break;
      }
    }
  });
  receiver
}
