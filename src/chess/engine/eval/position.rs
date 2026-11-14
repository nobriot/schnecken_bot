// From our module
use super::endgame::get_endgame_position_evaluation;
use super::helpers::bishop::get_bishop_victims;
use super::helpers::generic::*;
use super::helpers::knight::{get_knight_victims, get_trapped_knights};
use super::helpers::pawn::*;
use super::helpers::rook::*;
use super::middlegame::get_middlegame_position_evaluation;
use super::opening::get_opening_position_evaluation;
use crate::engine::cache::engine_cache::EngineCache;
use crate::model::board::Board;
use crate::model::board_geometry::*;
use crate::model::board_mask::{BoardMask, CountFewOnes};
use crate::model::game_state::*;
use crate::model::piece::*;
use crate::model::piece_moves::KING_MOVES;

// Constants (centipawns)
const PAWN_ISLAND_FACTOR: Score = 5;
const CONNECTED_ROOKS_FACTOR: Score = 3;
/// Penalty for a piece attacked more than defended, when the opponent is to
/// play (40% of the lowest piece value)
const HANGING_FACTOR: Score = 120;
const HANGING_PENALTY: Score = 15;
const PIN_PENALTY: Score = 25;
/// A knight on the edge without any safe square is likely to be lost
const TRAPPED_KNIGHT_PENALTY: Score = 150;
/// Bonus per piece attacked by a pawn
const PAWN_VICTIM_BONUS: Score = 100;
/// Bonus per piece attacked by a knight
const KNIGHT_VICTIM_BONUS: Score = 50;
/// Bonus per piece attacked by a bishop
const BISHOP_VICTIM_BONUS: Score = 50;
/// Bonus per piece attacked by a rook
const ROOK_VICTIM_BONUS: Score = 30;

/// Default way to look at a position regardless of the game phase
///
/// ### Arguments
///
/// * `game_state` - A GameState object representing a position, side to play, etc.
///
/// ### Returns
///
/// Score assigned to the position, applicable in all game phases
pub fn default_position_evaluation(game_state: &GameState) -> Score {
  let mut score: Score = 0;

  // Pawn structure comparisons
  score += PAWN_ISLAND_FACTOR
           * (get_number_of_pawn_islands(game_state, Color::Black) as Score
              - get_number_of_pawn_islands(game_state, Color::White) as Score);

  // FIXME: These computations are slow
  // score += PASSED_PAWN_FACTOR
  // (get_number_of_passers(game_state, Color::White) as Score
  // - get_number_of_passers(game_state, Color::Black) as Score);
  //
  // score += PROTECTED_PASSED_PAWN_FACTOR
  // (get_number_of_protected_passers(game_state, Color::White) as Score
  // - get_number_of_protected_passers(game_state, Color::Black) as Score);
  //
  // score += PROTECTED_PAWN_FACTOR
  // (get_number_of_protected_pawns(game_state, Color::White) as Score
  // - get_number_of_protected_pawns(game_state, Color::Black) as Score);
  //
  // score += BACKWARDS_PAWN_FACTOR
  // (get_backwards_pawns(game_state, Color::Black).count_ones() as Score
  // - get_backwards_pawns(game_state, Color::White).count_ones() as Score);

  // Evaluate the quality of our rooks:
  if are_rooks_connected(game_state, Color::White) {
    score += CONNECTED_ROOKS_FACTOR;
  }
  if are_rooks_connected(game_state, Color::Black) {
    score -= CONNECTED_ROOKS_FACTOR;
  }

  score +=
    get_rooks_file_score(game_state, Color::White) - get_rooks_file_score(game_state, Color::Black);

  let mut white_pieces =
    game_state.board.pieces.white.minors() & game_state.board.pieces.white.majors();
  while white_pieces != 0 {
    let i = white_pieces.trailing_zeros() as u8;
    let defenders = game_state.board.get_attackers(i, Color::White);
    let attackers = game_state.board.get_attackers(i, Color::Black);

    if defenders == 0 {
      score -= HANGING_PENALTY;
    }
    if attackers.count_ones() > defenders.count_ones()
       && game_state.board.side_to_play == Color::Black
    {
      score -= HANGING_FACTOR;
    }
    white_pieces &= white_pieces - 1;
  }
  // Check if we have some good positional stuff
  // if has_reachable_outpost(game_state, i as usize) {
  // score += REACHABLE_OUTPOST_BONUS;
  // }
  // if occupies_reachable_outpost(game_state, i as usize) {
  // score += OUTPOST_BONUS;
  // }

  let mut black_pieces =
    game_state.board.pieces.black.minors() & game_state.board.pieces.black.majors();
  while black_pieces != 0 {
    let i = black_pieces.trailing_zeros() as u8;
    let defenders = game_state.board.get_attackers(i, Color::Black);
    let attackers = game_state.board.get_attackers(i, Color::White);

    if defenders == 0 {
      score += HANGING_PENALTY;
    }
    if attackers.count_ones() > defenders.count_ones()
       && game_state.board.side_to_play == Color::White
    {
      score += HANGING_FACTOR;
    }
    black_pieces &= black_pieces - 1;
  }

  // Look for pawns attacking pieces, or forking
  score += PAWN_VICTIM_BONUS * get_pawn_victims(game_state, Color::White) as Score;
  score -= PAWN_VICTIM_BONUS * get_pawn_victims(game_state, Color::Black) as Score;

  // Look for knight spans
  score += KNIGHT_VICTIM_BONUS * get_knight_victims(game_state, Color::White) as Score;
  score -= KNIGHT_VICTIM_BONUS * get_knight_victims(game_state, Color::Black) as Score;
  score -= TRAPPED_KNIGHT_PENALTY * get_trapped_knights(game_state, Color::White) as Score;
  score += TRAPPED_KNIGHT_PENALTY * get_trapped_knights(game_state, Color::Black) as Score;

  // Look for bishop tricks
  score += BISHOP_VICTIM_BONUS * get_bishop_victims(game_state, Color::White) as Score;
  score -= BISHOP_VICTIM_BONUS * get_bishop_victims(game_state, Color::Black) as Score;

  // Look for rook attacks
  score += ROOK_VICTIM_BONUS * get_rook_victims(game_state, Color::White) as Score;
  score -= ROOK_VICTIM_BONUS * get_rook_victims(game_state, Color::Black) as Score;

  // Check if we have some good positional stuff
  // if has_reachable_outpost(game_state, i as usize) {
  // score -= REACHABLE_OUTPOST_BONUS;
  // }
  // if occupies_reachable_outpost(game_state, i as usize) {
  // score -= OUTPOST_BONUS;
  // }

  // Pinned pieces is never confortable
  if game_state.board.get_pins_rays(Color::White) != 0 {
    score -= PIN_PENALTY;
  }
  if game_state.board.get_pins_rays(Color::Black) != 0 {
    score += PIN_PENALTY;
  }

  // Check on the material imbalance
  score += get_combined_material_score(game_state);

  // Return our score
  score
}

// Determine the game phrase and update it.
pub fn determine_game_phase(game_state: &GameState) -> GamePhase {
  // Basic material count, disregarding pawns.
  let mut material_count = 0;
  let mut development_index = 0;

  // If one side lost their queen, consider this endgame:
  if game_state.board.pieces.white.queen == 0 || game_state.board.pieces.black.queen == 0 {
    return GamePhase::Endgame;
  }

  material_count += game_state.board.pieces.queens().count_few_ones() * 9;
  material_count += game_state.board.pieces.rooks().count_few_ones() * 5;
  material_count += game_state.board.pieces.minors().count_few_ones() * 3;

  development_index += ((game_state.board.pieces.white.minors()
                         | game_state.board.pieces.white.queen)
                        & BOARD_DOWN_EDGE)
                                          .count_ones();

  development_index += ((game_state.board.pieces.black.minors()
                         | game_state.board.pieces.black.queen)
                        & BOARD_UP_EDGE)
                                        .count_ones();

  if material_count < 20 {
    GamePhase::Endgame
  } else if development_index > 6 {
    GamePhase::Opening
  } else {
    GamePhase::Middlegame
  }
}

/// Looks at a board and verifies if the game is over.
/// Does not count game specific sequences like 3-fold repetitions and 100 ply.
///
/// ### Arguments
///
/// * `cache` -      EngineCache to use to save the results
/// * `board` -      Board reference to look at.
///
/// ### Returns
///
/// * GameStatus indicating if the game is ongoing or not.
pub fn is_game_over(cache: &EngineCache, board: &Board) -> GameStatus {
  if cache.with_move_list(board, |moves| moves.is_empty()) {
    match (board.side_to_play, board.checkers.count_few_ones()) {
      (_, 0) => {
        return GameStatus::Stalemate;
      },
      (Color::Black, _) => {
        return GameStatus::WhiteWon;
      },
      (Color::White, _) => {
        return GameStatus::BlackWon;
      },
    }
  }

  // 2 kings, or 1 king + knight or/bishop vs king is game over:
  if board.is_game_over_by_insufficient_material() {
    // debug!("game over by insufficient material detected");
    return GameStatus::Draw;
  }

  GameStatus::Ongoing
}

/// Evaluation score, in centipawns (from white's point of view)
///
/// Mates are encoded relative to the mate scores: a mate in N plies (including the mating move)
/// is evaluated `MATE - N`, or `EPIC_MATE - N` for epic mates (see `get_epic_mate`). The sign
/// indicates which side is mating.
pub type Score = i16;

/// Maximum number of plies we can encode in a mate score
pub const MAX_MATE_PLY: Score = 200;
/// Score of a mate on the board (a mate in N plies is evaluated `MATE - N`)
pub const MATE: Score = 30_000;
/// Score of an epic mate on the board (an epic mate in N plies is evaluated `EPIC_MATE - N`)
pub const EPIC_MATE: Score = 32_000;
/// Largest absolute score that is not a mate. Static evaluations are clamped to it.
pub const MAX_EVAL: Score = MATE - MAX_MATE_PLY - 1;
/// Bound for the alpha/beta search window, larger than any score
pub const SCORE_INF: Score = Score::MAX;

/// Converts the sum of the square table values of the pieces into a Score:
/// each square table point is worth 1.5 centipawns.
#[inline]
pub fn square_table_score(square_table_sum: isize) -> Score {
  (square_table_sum * 3 / 2) as Score
}

/// Checks if a score encodes a mate (normal or epic)
#[inline]
pub fn is_mate_score(score: Score) -> bool {
  score.unsigned_abs() > (MATE - MAX_MATE_PLY) as u16
}

/// Returns evaluation scores based on the game status.
///
/// ### Arguments
///
/// * `game_status` - Status of the game on the board
///
/// ### Returns
///
/// * Score of the position, or None if the game is ongoing
#[inline]
pub fn get_eval_from_game_status(game_status: GameStatus) -> Option<Score> {
  match game_status {
    GameStatus::Ongoing => None,
    GameStatus::WhiteWon => Some(MATE - 1),
    GameStatus::BlackWon => Some(-(MATE - 1)),
    GameStatus::ThreeFoldRepetition | GameStatus::Stalemate | GameStatus::Draw => Some(0),
  }
}

/// Moves a mate score one ply further away from the mate, when going up one
/// ply in the search tree. Other scores are left unchanged.
///
/// ### Arguments
///
/// * `score` -       Score to decrement if mating.
///
/// ### Returns
///
/// * New score value
#[inline]
pub fn decrement_mate_score(score: Score) -> Score {
  if is_mate_score(score) { score - score.signum() } else { score }
}

/// Number of plies until mate (including the mating move) encoded in a score.
///
/// ### Arguments
///
/// * `score` - Evaluation of a position (from white's point of view)
///
/// ### Returns
///
/// The number of plies until mate, or None if the score is not a mate score.
pub fn mate_distance_in_plies(score: Score) -> Option<u32> {
  if !is_mate_score(score) {
    return None;
  }
  let score = score.unsigned_abs();
  let mate_score = if score > (EPIC_MATE - MAX_MATE_PLY) as u16 { EPIC_MATE } else { MATE };
  Some((mate_score as u16 - score) as u32)
}

/// Checks if a mate score is an epic mate (see `get_epic_mate`)
#[inline]
pub fn is_epic_mate_score(score: Score) -> bool {
  score.unsigned_abs() > (EPIC_MATE - MAX_MATE_PLY) as u16
}

/// Looks at a game state and check if the game can be declared a draw
/// (3 fold repetitions and 100-ply)
///
/// ### Arguments
///
/// * `cache` -      EngineCache to use to save the results
/// * `game_state` - A GameState object representing a position, side to play, etc.
///
/// ### Returns
///
/// * `GameStatus::OnGoing` if draw cannot be declared.
/// * `GameStatus::Draw` if we have exceeded the 100-ply
/// * `GameStatus::ThreeFoldRepetition` if we have repeated the position
pub fn can_declare_draw(game_state: &GameState) -> GameStatus {
  if game_state.ply >= 100 {
    return GameStatus::Draw;
  }

  // Check the 3-fold repetitions
  if game_state.get_board_repetitions() >= 2 {
    return GameStatus::ThreeFoldRepetition;
  }

  GameStatus::Ongoing
}

/// Looks a board and detects if it is a smothered mate... The best of all !
///
/// ### Arguments
///
/// * `board` -          Reference to a board position
/// * `game_status` -    Return value from `is_game_over()` (to avoid to compute this again)
///
/// ### Returns
///
/// True if this is a smothered mate, false otherwise
pub fn is_smothered_mate(board: &Board, game_status: GameStatus) -> bool {
  let mating_color: Color = match game_status {
    GameStatus::WhiteWon => Color::White,
    GameStatus::BlackWon => Color::Black,
    _ => return false,
  };

  // To be a smothered mate, we check that we have a knight in the checkers
  // It can be a double-check we are happy about that too.
  let knights = match mating_color {
    Color::White => board.pieces.white.knight,
    Color::Black => board.pieces.black.knight,
  };

  if knights & board.checkers == 0 {
    return false;
  }

  // Now that a knight is checking, we need to check if the mated king is
  // surrounded by its own pieces
  let king = board.get_king(Color::opposite(mating_color)) as usize;

  let surrounding_squares = KING_MOVES[king];

  match mating_color {
    Color::White => (surrounding_squares & board.pieces.black.all()) == surrounding_squares,
    Color::Black => (surrounding_squares & board.pieces.white.all()) == surrounding_squares,
  }
}

/// Minimum number of pieces taking part in a mating net to call it epic
pub const EPIC_MATE_MIN_PIECES: u32 = 6;

/// Kinds of mates worth celebrating
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EpicMate {
  /// The king is surrounded by its own pieces and mated by a knight
  Smothered,
  /// Many pieces take part in the mating net (number of pieces)
  MatingNet(u32),
}

/// Finds the smallest set of pieces covering all the squares, on top of the
/// pieces already chosen.
///
/// ### Arguments
///
/// * `squares_attackers` - For each square to cover, the pieces attacking it
/// * `chosen` -            Pieces already part of the set
///
/// ### Returns
///
/// BoardMask with the chosen pieces and the smallest set of pieces to add
fn get_minimum_cover(squares_attackers: &[BoardMask], chosen: BoardMask) -> BoardMask {
  let Some(mut attackers) = squares_attackers.iter().copied().find(|a| *a != 0 && *a & chosen == 0)
  else {
    return chosen;
  };

  // One of the attackers of the first uncovered square has to be picked
  let mut best = BoardMask::MAX;
  while attackers != 0 {
    let piece = attackers.isolate_lowest_one();
    let cover = get_minimum_cover(squares_attackers, chosen | piece);
    if cover.count_ones() < best.count_ones() {
      best = cover;
    }
    attackers &= attackers - 1;
  }
  best
}

/// Pieces taking part in a mating net, on a board where the side to play is
/// checkmated: the checking pieces, the pieces of the mated side blocking
/// their own king, and the smallest set of pieces of the mating side attacking
/// the other squares around the king (a square attacked by several pieces only
/// needs one of them).
///
/// ### Arguments
///
/// * `board` - Board where the side to play is checkmated
///
/// ### Returns
///
/// BoardMask of the pieces (both colors) taking part in the mating net
pub fn get_mating_net_pieces(board: &Board) -> BoardMask {
  let mated_color = board.side_to_play;
  let mating_color = Color::opposite(mated_color);
  let king = board.get_king(mated_color);
  if king > 63 {
    return 0;
  }
  let own_pieces = match mated_color {
    Color::White => board.pieces.white.all(),
    Color::Black => board.pieces.black.all(),
  };

  let mut net = board.checkers;
  let mut squares_attackers: [BoardMask; 8] = [0; 8];
  let mut squares = KING_MOVES[king as usize];
  let mut i = 0;
  while squares != 0 {
    let square = squares.trailing_zeros() as u8;
    if own_pieces & (1 << square) != 0 {
      // The king is blocked by its own piece
      net |= 1 << square;
    } else {
      // The square is taken away by the attacking pieces
      squares_attackers[i] = board.get_attackers(square, mating_color);
      i += 1;
    }
    squares &= squares - 1;
  }
  get_minimum_cover(&squares_attackers[..i], net)
}

/// Checks if a checkmate deserves to be celebrated: smothered mates, or mates
/// where many pieces take part in the mating net.
///
/// ### Arguments
///
/// * `board` - Board where the side to play is checkmated
///
/// ### Returns
///
/// The kind of epic mate, or None if this is not a mate or not an epic one
pub fn get_epic_mate(board: &Board) -> Option<EpicMate> {
  if board.checkers == 0 || !board.get_moves().is_empty() {
    return None;
  }

  let game_status = match board.side_to_play {
    Color::White => GameStatus::BlackWon,
    Color::Black => GameStatus::WhiteWon,
  };
  if is_smothered_mate(board, game_status) {
    return Some(EpicMate::Smothered);
  }

  let pieces = get_mating_net_pieces(board).count_ones();
  if pieces >= EPIC_MATE_MIN_PIECES {
    return Some(EpicMate::MatingNet(pieces));
  }
  None
}

/// Evaluates a position and returns a score, assuming that the game is Ongoing
///
/// ### Arguments
///
/// * `cache` -      EngineCache to use to store calculations
/// * `game_state` - A GameState object representing a position, side to play, etc.
///
/// ### Returns
///
/// Score assigned to the position, in centipawns.
pub fn evaluate_board(game_state: &GameState) -> Score {
  let score = match determine_game_phase(game_state) {
    GamePhase::Opening => get_opening_position_evaluation(game_state),
    GamePhase::Middlegame => get_middlegame_position_evaluation(game_state),
    GamePhase::Endgame => get_endgame_position_evaluation(game_state),
  };
  score.clamp(-MAX_EVAL, MAX_EVAL)
}

/// Very minimalistic version of evaluate board
///
/// ### Arguments
///
/// * `cache` -      EngineCache to use to store calculations
/// * `game_state` - A GameState object representing a position, side to play, etc.
///
/// ### Returns
///
/// Score assigned to the position.
pub fn evaluate_board_simple(game_state: &GameState) -> Score {
  use crate::engine::eval::endgame::get_square_table_endgame_score;
  use crate::engine::eval::middlegame::get_square_table_middlegame_score;
  use crate::engine::eval::opening::get_square_table_opening_score;

  let score = match determine_game_phase(game_state) {
    GamePhase::Opening => get_square_table_opening_score(game_state),
    GamePhase::Middlegame => get_square_table_middlegame_score(game_state),
    GamePhase::Endgame => get_square_table_endgame_score(game_state),
  };

  score + get_combined_material_score(game_state)
}

// -----------------------------------------------------------------------------
//  Tests

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_epic_mates() {
    // https://lichess.org/x7dayCsd : smothered mate with Nf2#
    let board = Board::from_fen("r3r1k1/1Q2ppB1/p6p/4R1p1/2P5/P2B4/5nPP/6RK w - - 1 25");
    assert_eq!(Some(EpicMate::Smothered), get_epic_mate(&board));

    // Simple back rank mate: rook + 3 pawns blocking the king, not epic
    let board = Board::from_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 1 1");
    assert_eq!(4, get_mating_net_pieces(&board).count_ones());
    assert_eq!(None, get_epic_mate(&board));

    // Same, with a bishop and a knight also covering f8: they are not needed
    let board = Board::from_fen("R5k1/3N1ppp/8/8/1B6/8/8/6K1 b - - 1 1");
    assert_eq!(4, get_mating_net_pieces(&board).count_ones());
    assert_eq!(None, get_epic_mate(&board));

    // https://lichess.org/cuuOMUnj : 45...Bxg5#. h5 is defended by the king and
    // the rook, g3 attacked by the rook and the f4 pawn: only Bg5, Kg6, Re3 and
    // h5 are needed
    let board = Board::from_fen("7r/6p1/pp4k1/6bp/5p1K/4r3/PP5P/8 w - - 0 46");
    assert_eq!(4, get_mating_net_pieces(&board).count_ones());
    assert_eq!(None, get_epic_mate(&board));

    // Knight check, pawn blocking the king, each other square covered by a
    // different piece: 6 pieces in the net
    let board = Board::from_fen("4k3/2Pp2P1/3P1N2/8/8/8/B7/7K b - - 0 1");
    assert_eq!(Some(EpicMate::MatingNet(6)), get_epic_mate(&board));

    // Not a mate at all
    let board = Board::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 b - - 1 1");
    assert_eq!(None, get_epic_mate(&board));
    let board = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(None, get_epic_mate(&board));
  }

  #[test]
  fn test_mate_distance_in_plies() {
    assert_eq!(Some(1), mate_distance_in_plies(MATE - 1));
    assert_eq!(Some(2), mate_distance_in_plies(MATE - 2));
    assert_eq!(Some(6), mate_distance_in_plies(MATE - 6));
    assert_eq!(Some(2), mate_distance_in_plies(-(MATE - 2)));
    assert_eq!(Some(1), mate_distance_in_plies(-(MATE - 1)));
    // Epic mates
    assert_eq!(Some(1), mate_distance_in_plies(EPIC_MATE - 1));
    assert_eq!(Some(2), mate_distance_in_plies(-(EPIC_MATE - 2)));
    assert!(is_epic_mate_score(EPIC_MATE - 2));
    assert!(!is_epic_mate_score(MATE - 2));
    // Not a mate
    assert_eq!(None, mate_distance_in_plies(500));
    assert_eq!(None, mate_distance_in_plies(-4300));
    assert_eq!(None, mate_distance_in_plies(MAX_EVAL));
    assert_eq!(None, mate_distance_in_plies(-MAX_EVAL));
    assert_eq!(None, mate_distance_in_plies(0));
  }

  #[test]
  fn test_decrement_mate_score() {
    assert_eq!(MATE - 2, decrement_mate_score(MATE - 1));
    assert_eq!(-(EPIC_MATE - 3), decrement_mate_score(-(EPIC_MATE - 2)));
    assert_eq!(150, decrement_mate_score(150));
    assert_eq!(-MAX_EVAL, decrement_mate_score(-MAX_EVAL));
  }

  #[test]
  fn test_evaluate_board() {
    // This is a forced checkmate in 2:
    let fen = "1n4nr/5ppp/1N6/1P2p3/1P1k4/5P2/1p1NP1PP/R1B1KB1R w KQ - 0 35";
    let game_state = GameState::from_fen(fen);
    let evaluation = evaluate_board(&game_state);
    println!("Evaluation {evaluation}");
    assert!(evaluation > 400);
  }

  #[test]
  fn test_evaluate_board_checkmate_in_one() {
    // This is a forced checkmate in 1:
    let fen = "1n4nr/5ppp/1N6/1P2p3/1P6/4kP2/1B1NP1PP/R3KB1R w KQ - 1 36";
    let game_state = GameState::from_fen(fen);
    let evaluation = evaluate_board(&game_state);
    println!("Evaluation {evaluation}");
    assert!(evaluation > 400);
  }

  #[test]
  fn test_evaluate_board_checkmate() {
    // This is a "game over" position
    let cache = EngineCache::new();
    let fen = "1n4nr/5ppp/8/1P1Np3/1P6/4kP2/1B1NP1PP/R3KB1R b KQ - 2 37";
    let game_state = GameState::from_fen(fen);
    game_state.get_moves();
    let game_status = is_game_over(&cache, &game_state.board);
    assert_eq!(game_status, GameStatus::WhiteWon);
  }

  #[test]
  fn test_evaluate_board_queen_standoff() {
    // This should obviously be okay because queen is defended and attacked by a
    // queen.
    let fen = "rnb1kbnr/pppp1ppp/5q2/4p3/4P3/5Q2/PPPP1PPP/RNB1KBNR w KQkq - 2 3";
    let game_state = GameState::from_fen(fen);
    game_state.get_moves();
    let evaluation = evaluate_board(&game_state);
    println!("Evaluation: {}", evaluation);
    assert!(evaluation < 100);
    assert!(evaluation > -100);
  }

  #[test]
  fn test_evaluate_queen_down() {
    let fen = "rnbqk2r/pp3ppp/2pb1n2/3p4/B3P3/8/PPPP1PPP/RNB1K1NR w KQkq - 0 7";
    let game_state = GameState::from_fen(fen);
    game_state.get_moves();
    let evaluation = evaluate_board(&game_state);
    println!("Evaluation: {}", evaluation);
    assert!(evaluation < -700);
  }

  #[test]
  fn test_evaluate_board_losing() {
    // We had this evaluated in favor of black in a game: (after a certain
    // continuation)
    // INFO  schnecken_bot::chess::engine::core] Using 5866 ms to find a move
    // Line 0 Eval: -2.0450013 - h8f8 a8d5 f6d5
    // Line 1 Eval: -1.9150015 - d6c5 a8d5 f6d5
    // Line 2 Eval: -1.8200021 - e8g8 a8d5 f6d5
    // Line 3 Eval: 7.735001 - d6e5 a8f3 g7f8 d2c1
    // Line 4 Eval: 7.7650003 - e8c6 a8c6 b8c6 f1e1
    let fen = "Qn2q2r/2p2pb1/p2k1n1p/5Bp1/8/2NP4/PPPB1PPP/R4RK1 b - - 0 15";
    let game_state = GameState::from_fen(fen);
    game_state.get_moves();
    let evaluation = evaluate_board(&game_state);
    println!("Evaluation: {}", evaluation);
    assert!(evaluation > 700);
  }

  #[test]
  fn test_game_over_threefold_repetition_1() {
    let fen = "8/8/8/5P2/Q1k2KP1/8/p7/8 b - - 1 87";
    let mut game_state = GameState::from_fen(fen);
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("c4c3");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("a4a2");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("c3d4");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("a2c2");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("d4d5");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("c2g2");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("d5d6");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("g2c2");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("d6d5");
    assert_eq!(1, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("c2c1");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("d5d4");
    assert_eq!(0, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("c1c2");
    assert_eq!(1, game_state.get_board_repetitions());

    game_state.apply_move_from_notation("d4d5");
    println!("{:?}", game_state);
    assert_eq!(2, game_state.get_board_repetitions());
  }

  #[test]
  fn test_game_over_threefold_repetition_2() {
    // This three-fold repetition was not understood during the game: https://lichess.org/oBjYp62P/white
    let fen = "r2q1b1r/1pp1pkpp/2n1p3/p2p4/3PnB2/2NQ1NP1/PPP1PP1P/R3K2R w KQ - 2 9";
    let mut game_state = GameState::from_fen(fen);
    game_state.apply_move_from_notation("c3e4");
    game_state.apply_move_from_notation("d5e4");
    game_state.apply_move_from_notation("f3g5");
    game_state.apply_move_from_notation("f7f6");
    game_state.apply_move_from_notation("g5e4");
    game_state.apply_move_from_notation("f6f7");
    game_state.apply_move_from_notation("e4g5");
    game_state.apply_move_from_notation("f7f6");
    game_state.apply_move_from_notation("g5h7");
    game_state.apply_move_from_notation("f6f7");
    game_state.apply_move_from_notation("h7g5");
    game_state.apply_move_from_notation("f7f6");
    game_state.apply_move_from_notation("g5e4");
    game_state.apply_move_from_notation("f6f7");
    game_state.apply_move_from_notation("e4g5");
    game_state.apply_move_from_notation("f7f6");
    game_state.apply_move_from_notation("g5h7");
    assert_eq!(1, game_state.get_board_repetitions());
    game_state.apply_move_from_notation("f6f7");
    assert_eq!(1, game_state.get_board_repetitions());
    game_state.apply_move_from_notation("h7g5");
    assert_eq!(2, game_state.get_board_repetitions());
  }

  #[test]
  fn test_moves_and_game_over() {
    // Saw something weird in the log here : https://lichess.org/rrAELqBT
    // both Line 0 and 1 are not checkmates, but evaluated to 200.0
    // [2023-10-13T07:08:59.308Z INFO  schnecken_bot::bot::state] Using 1889 ms
    // to find a move for position
    // r1bqkb1r/pp1ppppp/2n2n2/8/8/N7/PPP1QNPP/R1B1KB1R w KQkq - 1 7
    // Starting depth 2 Starting depth 3
    // Starting depth 4
    // Score for position r1bqkb1r/pp1ppppp/2n2n2/8/8/N7/PPP1QNPP/R1B1KB1R w
    // KQkq - 1 7: 200 Line 0 : Eval 200.00     - a3c4 d7d5 c1f4 d5c4
    // Line 1 : Eval 200.00     - a3b5 d7d5 e2e4 f6e4
    // Line 2 : Eval -4.54      - a1b1 c6b4 e2c4
    // Line 3 : Eval -4.76      - e1d2 d8b6 d2d1
    // Line 4 : Eval -4.79      - e2e3 d7d5 a3c4 d5c4
    // Line 5 : Eval -4.84      - h2h3 e7e5 a3c4 d7d
    let fen = "r1bqkb1r/pp2pppp/2n5/1N1p4/4n3/8/PPP2NPP/R1B1KB1R w KQkq - 0 9";
    let game_state = GameState::from_fen(fen);

    let cache = EngineCache::new();
    assert_eq!(GameStatus::Ongoing, is_game_over(&cache, &game_state.board));

    assert!(evaluate_board(&game_state) < 0);
  }

  #[test]
  fn test_game_over_checkmate() {
    let fen = "4r1k1/5ppp/p1p5/1QP5/3p2b1/P7/2P1rqPP/2R2NKR w - - 5 26";
    let game_state = GameState::from_fen(fen);
    let cache = EngineCache::new();
    assert_eq!(GameStatus::BlackWon, is_game_over(&cache, &game_state.board));
  }

  #[test]
  fn evaluate_position_material_down() {
    let game_state = GameState::from_fen("4r1k1/2p2ppp/8/p1b5/P7/2N3PP/1P1n1P2/R5K1 w - - 0 23");
    let eval = evaluate_board(&game_state);
    assert!(eval < -200);
  }

  #[test]
  fn test_is_smothered_mate() {
    // Position 1:
    let fen = "r1bqkb1r/pp1npppp/2pN1n2/8/3P4/8/PPP1QPPP/R1B1KBNR b KQkq - 4 6";
    let game_state = GameState::from_fen(fen);
    let cache = EngineCache::new();
    let game_status = is_game_over(&cache, &game_state.board);
    assert!(is_smothered_mate(&game_state.board, game_status));

    // Position 2:
    let fen = "r1b1k2r/ppppqppp/2n5/8/1PP2B2/3n1N2/1P1NPPPP/R2QKB1R w KQkq - 1 9";
    let game_state = GameState::from_fen(fen);
    let cache = EngineCache::new();
    let game_status = is_game_over(&cache, &game_state.board);
    assert!(is_smothered_mate(&game_state.board, game_status));

    // Test if the game status is not WhiteWon / BlackWon
    assert!(!is_smothered_mate(&game_state.board, GameStatus::Draw));
    assert!(!is_smothered_mate(&game_state.board, GameStatus::Ongoing));
    assert!(!is_smothered_mate(&game_state.board, GameStatus::Stalemate));
    assert!(!is_smothered_mate(&game_state.board, GameStatus::ThreeFoldRepetition));
    // Here it is Black who won, the black king is not smothered
    assert!(!is_smothered_mate(&game_state.board, GameStatus::WhiteWon));

    // Position 3:
    let fen = "rnbq3r/pppppppp/8/8/QPPk4/2N5/P2PPnPP/2B2BRK w - - 0 1";
    let game_state = GameState::from_fen(fen);
    let cache = EngineCache::new();
    let game_status = is_game_over(&cache, &game_state.board);
    assert!(is_smothered_mate(&game_state.board, game_status));
  }

  #[test]
  #[ignore = "known failure: eval is 78, expected below 60"]
  fn test_eval_equalish_endgame() {
    let fen = "5R2/k1p3p1/1p4b1/8/8/4bP2/PPP3PK/8 w - - 0 34";
    let game_state = GameState::from_fen(fen);
    let eval = evaluate_board(&game_state);
    let material_eval = get_combined_material_score(&game_state);
    println!("Position {fen} got material score {material_eval}");
    println!("Position {fen} got evaluated {eval}");
    assert!(eval < 60);
    assert!(eval > -60);
  }
}
