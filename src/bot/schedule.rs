//! Weekly schedule of who we play: bots and their tournaments on weekdays,
//! and only humans during week-ends, when many more humans are online and
//! looking for a game.
//!
//! Week-ends are UTC week-ends, like all the Lichess dates: Saturday and
//! Sunday, from midnight to midnight.

use std::time::{SystemTime, UNIX_EPOCH};

// -----------------------------------------------------------------------------
// Constants

/// Number of milliseconds in a day
const DAY_MS: u64 = 24 * 60 * 60 * 1000;
/// Weekday of the Unix epoch (Thursday January 1st 1970), as the number of
/// days since the last Sunday
const EPOCH_THURSDAY: u64 = 4;

// -----------------------------------------------------------------------------
// Functions

/// Checks if a Lichess timestamp (milliseconds since the Unix epoch) falls on
/// a Saturday or a Sunday, when we only play humans: no bots, no tournaments.
pub fn is_weekend(now_ms: u64) -> bool {
  matches!((now_ms / DAY_MS + EPOCH_THURSDAY) % 7, 0 | 6) // Sunday, Saturday
}

/// Day of a Lichess timestamp, as the number of days since the Unix epoch:
/// UTC days, like all the Lichess dates.
pub fn day_index(now_ms: u64) -> u64 {
  now_ms / DAY_MS
}

/// Current time in milliseconds since the Unix epoch, like Lichess timestamps
pub fn now_ms() -> u64 {
  SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}
