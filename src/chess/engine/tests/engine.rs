//------------------------------------------------------------------------------
// Engine black-box Tests, checking sanity
use crate::engine::*;

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_2Dxi9wZH() {
  // Engine came up with sacking the knight on this game. This should be
  // avoided. [2023-10-05T06:38:53.763Z INFO  schnecken_bot::bot::state] Using
  // 639 ms to find a move for position
  // rn1qkbnr/p1p2ppp/8/1N1pNb2/8/8/PPPPPPPP/R1BQKB1R w KQkq - 1 5 Starting
  // depth 2 Starting depth 3
  // Score for position rn1qkbnr/p1p2ppp/8/1N1pNb2/8/8/PPPPPPPP/R1BQKB1R w KQkq
  // - 1 5: 4.8500004 Line 0 : Eval 4.85       - e5f7 e8f7 e2e3
  // Line 1 : Eval 4.67       - d2d4 g8h6
  // Line 2 : Eval 4.62       - b5c3 b8a6
  // Line 3 : Eval 4.52       - b5d4 f5e6
  // Line 4 : Eval 4.47       - e2e3 g8h6
  // Line 5 : Eval 4.27       - a2a4 d8d7
  // Line 6 : Eval 4.22       - c2c4 d8d7
  // Line 7 : Eval 4.22       - d2d3 d8d7
  // Line 8 : Eval 4.10       - e5d3 g8h6
  // Line 9 : Eval 4.07       - g2g4 f5e4 f2f3
  // ---- SNIP ----

  let mut engine = Engine::new(false);
  engine.set_position("rn1qkbnr/p1p2ppp/8/1N1pNb2/8/8/PPPPPPPP/R1BQKB1R w KQkq - 1 5");
  engine.options.max_search_time = 639;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(engine.get_best_move().unwrap().to_string() != "e5f7");
  let eval = analysis.get(0).eval;
  assert!(eval > 200);
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_w1mLoTRZ() {
  // [2023-10-26T10:13:15.054Z INFO  schnecken_bot::bot::state] Using 1758 ms to
  // find a move for position
  // r2q1rk1/pp2bppp/2p2n2/4p3/3pP1bP/2NQ4/PPPP1PPR/RNB2K2 w - - 0 13
  // Score for position r2q1rk1/pp2bppp/2p2n2/4p3/3pP1bP/2NQ4/PPPP1PPR/RNB2K2 w
  // -
  // - 0 13: -2.2133334 Line 0 : Eval -2.21      - h2h1 d8d6 f1g1 d4c3
  // Line 1 : Eval -2.36      - a2a3 d8d6 f1g1 d4c3
  // Line 2 : Eval -2.41      - c3a4 d8d6 b1c3
  // Line 3 : Eval -2.46      - a2a4 d8d6 f1g1 d4c3
  // Line 4 : Eval -2.56      - h4h5 d8d6 h5h6
  // Line 5 : Eval -2.60      - f2f3 g4e6 f1g1 d4c3
  // Line 6 : Eval -2.61      - b2b3 d8d6 c1b2
  // Line 7 : Eval -2.66      - g2g3 d8d6 f1g1 d4c3
  // Line 8 : Eval -2.75      - c3e2 g4e2 f1e2
  // Line 9 : Eval -2.76      - f1e1 d8d6 b1a3 d4c3
  // Line 10: Eval -3.09      - f2f4 e5f4 f1g1
  // Line 11: Eval -3.16      - b2b4 e7b4 c1b2
  // Line 12: Eval -3.34      - d3g3 d4c3 b1c3
  // Line 13: Eval -3.49      - d3c4 d4c3 b1c3
  // Line 14: Eval -4.15      - f1g1 g4h5 c3e2 h5e2
  // Line 15: Eval -4.42      - c3d1 g4d1 b1c3
  // Line 16: Eval -4.59      - h2h3 g4h3 g2h3
  // Line 17: Eval -4.77      - c3b5 c6b5 b1c3 d4c3
  // Line 18: Eval -5.32      - c3d5 c6d5 b1c3
  // Line 19: Eval -5.37      - b1a3 d4c3 d3c3 e7a3
  // Line 20: Eval -10.03     - d3h3 g4h3 h2h3
  // Line 21: Eval -10.23     - d3e2 g4e2 f1e2
  // Line 22: Eval -10.78     - d3f3 g4f3 g2f3
  // Line 23: Eval -11.62     - d3e3 d4e3 d2e3
  // Line 24: Eval -11.78     - d3d4 d8d4 d2d3
  // Line 25: Eval -12.44     - d3a6 b7a6 f1g1
  // Line 26: Eval -12.74     - d3b5 c6b5 f1g1
  let mut engine = Engine::new(false);
  engine.set_position("r2q1rk1/pp2bppp/2p2n2/4p3/3pP1bP/2NQ4/PPPP1PPR/RNB2K2 w - - 0 13");
  engine.options.max_search_time = 1758;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  let best_move_string = engine.get_best_move().unwrap().to_string();
  assert!(best_move_string == "c3e2" || best_move_string == "f2f3");
  let eval = analysis.get(0).eval;
  assert!(eval < -200);
}

#[test]
#[ignore = "known failure: eval is 74, expected above 100"]
#[allow(non_snake_case)]
fn engine_earch_real_game_W89VkRfp() {
  let mut engine = Engine::new(false);
  engine.set_position("4r1k1/2p2ppp/8/p1b5/P3n3/2N4P/1P1B1PP1/R5K1 w - - 1 22");
  engine.options.max_search_time = 1624;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(engine.get_best_move().unwrap().to_string() == "c3e4");
  let eval = analysis.get(0).eval;
  assert!(eval > 100);
}

#[test]
fn engine_select_best_move_checkmate_in_one() {
  // This is a forced checkmate in 1:
  let mut engine = Engine::new(false);
  engine.set_position("1n4nr/5ppp/1N6/1P2p3/1P6/4kP2/1B1NP1PP/R3KB1R w KQ - 1 36");
  engine.options.max_depth = 2;
  engine.go();

  // println!("engine analysis: {:#?}", engine.analysis.scores);
  engine.print_evaluations();
  let expected_move = Move::from_string("b6d5");
  assert_eq!(expected_move, engine.get_best_move().unwrap());
}

#[test]
fn engine_select_best_move_checkmate_in_one_for_black() {
  // This is a forced checkmate in 1 for black:
  let mut engine = Engine::new(false);
  engine.set_position("8/8/2p1pkp1/p3p3/P1P1P1P1/6q1/7q/3K4 b - - 2 55");
  engine.options.max_depth = 2;
  engine.go();

  // println!("engine analysis: {:#?}", engine.analysis.scores);
  engine.print_evaluations();
  let expected_move = Move::from_string("g3g1");
  assert_eq!(expected_move, engine.get_best_move().unwrap());
}

#[test]
fn engine_select_best_move_checkmate_in_two() {
  // This is a forced checkmate in 2: c1b2 d4e3 b6d5
  let mut engine = Engine::new(false);
  engine.set_position("1n4nr/5ppp/1N6/1P2p3/1P1k4/5P2/1p1NP1PP/R1B1KB1R w KQ - 0 35");
  engine.options.max_search_time = 5000;
  engine.options.max_depth = 3;
  engine.go();

  engine.print_evaluations();
  let expected_move = "c1b2";
  assert_eq!(expected_move, engine.get_best_move().unwrap().to_string());
  let analysis = engine.get_analysis();
  // b6d5# is not an epic mate: only 5 pieces are needed in the mating net
  // (Nd5, Ke1, e2, Bb2 and f3 or Nd2)
  let mut game_state = GameState::from_fen(engine.position.to_fen().as_str());
  for mv in ["c1b2", "d4e3", "b6d5"] {
    game_state.apply_move_from_notation(mv);
  }
  assert_eq!(5, get_mating_net_pieces(&game_state.board).count_ones());
  assert_eq!(None, get_epic_mate(&game_state.board));
  assert_eq!(analysis.get(0).eval, MATE - 3);
}

#[test]
fn engine_select_find_best_defensive_move() {
  // Only good defense is : h8f8
  let mut engine = Engine::new(false);
  engine.set_position("r1bqk2r/ppppbp1p/2n5/3Bp1pQ/4P3/3P4/PPPN1PPP/R3K1NR b KQq - 0 7");
  engine.options.max_search_time = 5000;
  engine.options.max_depth = 8;
  engine.go();

  engine.print_evaluations();
  let expected_move = "h8f8";
  assert_eq!(expected_move, engine.get_best_move().unwrap().to_string());
}

#[test]
fn engine_save_the_last_knight() {
  // Game: https://lichess.org/iavzLpKc
  let mut engine = Engine::new(false);
  engine.set_position("4r1k1/1p6/7p/p4p2/Pb1p1P2/1PN3P1/2P1P1K1/r7 w - - 0 34");
  engine.options.max_depth = 20;
  engine.options.max_search_time = 7863;
  engine.go();

  let good_moves = [Move::from_string("c3b5"), Move::from_string("c3d5")];
  let engine_move = engine.get_best_move().unwrap();
  engine.print_evaluations();
  if !good_moves.contains(&engine_move) {
    panic!("Expected either c3b5 or c3d5, but instead we have {}", engine_move);
  }
}

#[test]
fn engine_promote_this_pawn() {
  let mut engine = Engine::new(false);
  engine.set_position("8/P7/4kN2/4P3/1K3P2/4P3/8/8 w - - 7 76");
  engine.options.max_depth = 20;
  engine.options.max_search_time = 855;
  engine.go();

  engine.print_evaluations();
  let expected_move = Move::from_string("a7a8Q");
  assert_eq!(expected_move, engine.get_best_move().unwrap());
}

#[test]
fn engine_go_and_stop() {
  let mut engine = Engine::new(false);
  // Note: Avoid book moves here, it will return immediately no matter what.
  engine.set_position("rn2kbnr/ppp1pppp/8/3p4/P7/2NPPP1N/1PP1b1PR/R1B1KB2 b Qkq - 0 7");
  engine.options.max_depth = 0;
  engine.options.max_search_time = 0;
  engine.options.ponder = true;

  let engine_clone = engine.clone();
  let _handle = std::thread::spawn(move || engine_clone.go());

  std::thread::sleep(std::time::Duration::from_millis(20));

  assert!(engine.is_active());
  std::thread::sleep(std::time::Duration::from_millis(1000));
  assert!(engine.is_active());
  engine.stop();
  assert!(engine.is_active());

  std::thread::sleep(std::time::Duration::from_millis(50));
  assert!(!engine.is_active());

  // It actually takes super long before handle will be marked as finished.
  // std::thread::sleep(std::time::Duration::from_millis(300));
  // assert_eq!(true, handle.is_finished());
}

#[test]
fn engine_stop_handle() {
  let mut engine = Engine::new(false);
  engine.set_position("rn2kbnr/ppp1pppp/8/3p4/P7/2NPPP1N/1PP1b1PR/R1B1KB2 b Qkq - 0 7");
  engine.options.max_depth = 0;
  engine.options.max_search_time = 0;
  engine.options.ponder = true;
  let stop_handle = engine.stop_handle();

  // The search runs in its own thread, owning the engine
  let search = std::thread::spawn(move || {
    engine.go();
    engine.get_best_move()
  });

  std::thread::sleep(std::time::Duration::from_millis(200));
  assert!(!search.is_finished());
  stop_handle.stop();

  std::thread::sleep(std::time::Duration::from_millis(200));
  assert!(search.is_finished());
  assert!(search.join().unwrap().is_some());
}

#[test]
fn engine_bench_positions_per_second() {
  let mut engine = Engine::new(false);
  engine.set_position("4r1k1/1p6/7p/p4p2/Pb1p1P2/1PN3P1/2P1P1K1/r7 w - - 0 34");
  engine.options.max_search_time = 1000;
  engine.go();

  println!("Engine cache length: {}", engine.cache.len());
  // 100 kNPS would be nice. Right now we are at a very low number LOL
  assert!(engine.cache.len() > 100_000,
          "Number of NPS for engine analysis: {}",
          engine.cache.len());
}

#[test]
fn test_dont_hang_pieces_1() {
  // Got this in a game, hanging a knight, after thinking for 16_000 ms :
  // Line 0 Eval: 0.79999995 - f8h6 d5e4 d7d5 e4d3
  // Line 1 Eval: -0.30000085 - e4f6 d5d3
  // Line 2 Eval: 2.3999996 - b7b5 d5e4 d7d5 e4d3 e7e5 b1c3
  // Line 3 Eval: 2.5499997 - b7b6 d5e4 d7d5 e4d3 e7e5 b1c3
  // Line 4 Eval: 3.2999995 - c6b8 d5e4 d7d5 e4d3 b8c6 b1c3
  let mut engine = Engine::new(false);
  engine.set_position("r1bqkb1r/1ppppp1p/p1n5/3Q4/4n3/5N2/PPPP1PPP/RNB1KB1R b KQkq - 0 7");
  engine.options.max_search_time = 3000;
  engine.go();
  engine.print_evaluations();

  let best_move = engine.get_best_move().unwrap().to_string();

  if "e4f6" != best_move && "e4d6" != best_move {
    panic!("Should have been either e4f6 or e4d6, instead we have: {best_move}");
  }
}

#[test]
fn test_dont_hang_pieces_2() {
  // https://lichess.org/zcQesp7F#69
  // Here we blundered a rook playing e2f2
  // 2k5/pp5p/2p3p1/8/1PpP4/P5KP/4r2P/8 b - - 1 35
  // Using 1355 ms to find a move
  // Line 0 Eval: -9.860003 - e2f2 g3f2 c8b8 f2g1 c4c3 g1g2 c3c2 g2g1 c2c1Q
  // Line 1 Eval: -9.250003 - e2e5 d4e5 c8b8 g3g2 c4c3 e5e6 c3c2 e6e7 c2c1Q
  // Line 2 Eval: -7.820003 - e2a2 g3f3 a2a3 f3g2
  // Line 3 Eval: -8.105003 - e2h2 g3g4 h2e2
  // Line 4 Eval: -7.9150023 - e2d2 b4b5 d2d4
  // [2023-05-12T06:06:18Z INFO  schnecken_bot] Playing move e2f2 for game id
  // zcQesp7F

  let mut engine = Engine::new(false);
  engine.set_position("2k5/pp5p/2p3p1/8/1PpP4/P5KP/4r2P/8 b - - 1 35");
  engine.options.max_search_time = 1000;
  engine.go();
  engine.print_evaluations();
  let not_expected_move = Move::from_string("e2f2");
  assert!(not_expected_move != engine.get_best_move().unwrap(),
          "e2f2 should not be played!!");
}

// From game : https://lichess.org/SKF7qgMu -
// Did not capture the knight, it was very obvious to capture.
// Spent 2450 ms to come up with this crap: e5f5
#[test]
fn save_the_queen() {
  let mut engine = Engine::new(false);
  engine.set_position("rnbqk2r/pp3ppp/2pbpn2/3pQ3/B3P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 6");
  engine.options.max_search_time = 2450;
  engine.go();
  engine.print_evaluations();

  let game_state1 =
    GameState::from_fen("rnbqk2r/pp3ppp/2pQpn2/3p4/B3P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 6");
  println!("Static intermediate:  {}",
           engine.cache.get_eval(&game_state1.board).unwrap_or_default().eval);

  let game_state =
    GameState::from_fen("rnb1k2r/pp3ppp/2pqpn2/3p4/B3P3/8/PPPP1PPP/RNB1K1NR w KQkq - 0 7");
  println!("Static from cache:  {}",
           engine.cache.get_eval(&game_state.board).unwrap_or_default().eval);

  let static_eval = evaluate_board(&game_state);
  println!("Static eval: {static_eval}");

  let best_move = engine.get_best_move().unwrap().to_string();
  if "e5g5" != best_move && "e5d4" != best_move && "e5c3" != best_move {
    panic!("Should have been either e5g5, e5d4 or e5c3, instead we have: {best_move}");
  }
}

// From game : https://lichess.org/47V8eE5x -
// Did not capture the knight, it was very obvious to capture.
// Spent 2900 ms to come up with this crap: d7d5
#[test]
fn capture_the_damn_knight_1() {
  let mut engine = Engine::new(false);
  engine.set_position("rnb2r1k/pppp2pp/5N2/8/1bB5/8/PPPPQPPP/RNB1K2R b KQ - 0 9");
  engine.options.max_search_time = 2900;
  engine.go();
  engine.print_evaluations();

  let best_move = engine.get_best_move().unwrap().to_string();
  if "f8f6" != best_move && "g7f6" != best_move {
    panic!("Should have been either f8f6 or g7f6, instead we have: {best_move}");
  }
}

#[test]
fn evaluate_checkmate_with_castle() {
  let mut engine = Engine::new(false);
  engine.set_position("8/8/8/8/2nN4/1q6/ppP1NPPP/1k2K2R w K - 0 1");
  engine.options.max_search_time = 10;
  engine.go();
  engine.print_evaluations();

  assert_eq!("e1g1", engine.get_best_move().unwrap().to_string());
}

// Game https://lichess.org/Xjgkf4pp seemed really off. Testing some of the positions here
#[test]
fn test_select_pawn_capture() {
  let mut engine = Engine::new(false);
  engine.set_position("r2q1rk1/1pp1ppbp/p2p1np1/P7/6bP/R1N1Pn2/1PPP1PP1/2BQKB1R w K - 0 11");
  engine.options.max_search_time = 2000;
  engine.go();
  engine.print_evaluations();

  assert_eq!("g2f3", engine.get_best_move().unwrap().to_string());
}

#[test]
fn test_select_best_move_checkmate_in_two() {
  // This is a forced checkmate in 2: c1b2 d4e3 b6d5
  let mut engine = Engine::new(false);
  engine.set_position("1n4nr/5ppp/1N6/1P2p3/1P1k4/5P2/1p1NP1PP/R1B1KB1R w KQ - 0 35");
  engine.options.max_search_time = 5000;
  engine.go();
  engine.print_evaluations();

  let expected_move = "c1b2";
  assert_eq!(expected_move, engine.get_best_move().unwrap().to_string());
}

#[test]
fn test_select_best_move_checkmate_in_one() {
  // This is a forced checkmate in 1:
  let mut engine = Engine::new(false);
  engine.set_position("1n4nr/5ppp/1N6/1P2p3/1P6/4kP2/1B1NP1PP/R3KB1R w KQ - 1 36");
  engine.options.max_search_time = 5000;
  engine.go();
  engine.print_evaluations();
  let expected_move = Move::from_string("b6d5");
  assert_eq!(expected_move, engine.get_best_move().unwrap());
}

#[test]
fn test_avoid_threefold_repetitions() {
  use crate::model::board::Board;
  // Looks like we had a permutation bug that lead us into some 3-fold
  // repetitions [2023-07-04T12:36:47Z INFO
  // schnecken_bot::chess::engine::core] Using 1211 ms to find a move Line 0
  // Eval: 10.71348 - d1e2 / Permutation Line 1 Eval: 6.581044 - h2h3 /
  // Permutation Line 2 Eval: 6.461045 - g3g2 / Permutation
  // Line 3 Eval: 6.431045 - a1b1 / Permutation
  // Line 4 Eval: 6.391044 - g3g1 / Permutation

  let mut engine = Engine::new(false);
  engine.set_position("r7/1p4p1/5p1p/b3n1k1/p3P1P1/PbN3R1/1P1K3P/R1BB4 w - - 10 45");
  engine.options.max_search_time = 1200;
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/5p1p/b3n1k1/p3P1P1/PbN3R1/1P1K3P/R1BB4").hash);
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/5p1p/b3n1k1/p1b1P1P1/P1N3R1/1P1K3P/R1BB4").hash);
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/5p1p/b3n1k1/p1b1P1P1/P1N3R1/1P1KB2P/R1B5").hash);
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/5p1p/b3n1k1/p3P1P1/PbN3R1/1P1KB2P/R1B5").hash);
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/5p1p/b3n1k1/p3P1P1/PbN3R1/1P1K3P/R1BB4").hash);
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/5p1p/b3n1k1/p1b1P1P1/P1N3R1/1P1K3P/R1BB4").hash);
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/5p1p/b3n1k1/p1b1P1P1/P1N3R1/1P1KB2P/R1B5").hash);
  engine.position
        .last_positions
        .add(Board::from_fen("r7/1p4p1/2n2p1p/b5k1/p1b1P1P1/P1N3R1/1P1KB2P/R1B5").hash);

  engine.go();
  engine.print_evaluations();
  assert!(engine.get_best_move().unwrap() != Move::from_string("d1e2"));
}

#[test]
fn test_only_one_legal_move() {
  let mut engine = Engine::new(false);
  engine.set_position("5k2/R6P/8/2PKB3/1P6/1P1P1N2/5PP1/R7 b - - 0 67");
  engine.options.max_search_time = 942;

  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(engine.get_best_move().unwrap() == Move::from_string("f8e8"));
}

#[test]
fn capture_the_bishop() {
  let mut engine = Engine::new(false);
  engine.set_position("rnbqk1nr/pp3ppp/2p5/1Q1p4/1b1Pp3/2N2N2/PPP1PPPP/R1B1KB1R w KQkq - 0 6");
  engine.options.max_search_time = 1875;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(engine.get_best_move().unwrap().to_string() == "b5b4");
}

#[test]
fn endgame_evaluation_search() {
  let mut engine = Engine::new(false);
  engine.set_position("1K6/2Q5/8/8/8/3k4/8/8 w - - 0 1");
  engine.options.max_search_time = 800;
  engine.go();
  engine.print_evaluations();
  let bad_moves = vec!["c7c4", "c7c3", "c7c2", "c7d8", "c7c8", "c7b7", "c7a7", "c7e7", "c7f7",
                       "c7d7", "c7g7", "c7h7", "b8a8", "b8a7",];
  assert!(!bad_moves.contains(&engine.get_best_move().unwrap().to_string().as_str()));
}

#[test]
#[allow(non_snake_case)]
fn evaluate_real_game_0BYxLu3V_example_1() {
  // https://lichess.org/0BYxLu3V has plently of blunders.
  //
  let mut engine = Engine::new(false);
  engine.set_position("r1b1kbnr/pppp1p1p/4pqp1/8/3nP3/2NQ1N2/PPPP1PPP/R1B1KB1R b KQkq - 7 6");
  engine.options.max_search_time = 1897;
  // engine.options.max_depth = 3);
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(engine.get_best_move().unwrap() != Move::from_string("f8d6"));
  assert!(engine.get_best_move().unwrap() != Move::from_string("f6d8"));
}

#[test]
#[allow(non_snake_case)]
fn evaluate_real_game_0BYxLu3V_example_2() {
  // https://lichess.org/0BYxLu3V has plently of blunders.
  //
  let mut engine = Engine::new(false);
  engine.set_position("r1b1k1nr/pppp1p1p/3bpqp1/8/3QP3/2N2N2/PPPP1PPP/R1B1KB1R b KQkq - 0 7");
  engine.options.max_search_time = 1870;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(engine.get_best_move().unwrap() != Move::from_string("d6e5"));
}

#[test]
fn evaluate_real_game_no8g7oup_example() {
  // https://lichess.org/no8g7oup
  //
  let mut engine = Engine::new(false);
  engine.set_position("r4rk1/2p5/p2pq2p/1p4p1/3Qb1n1/2N5/PPn1K1PP/R1B2B1R b - - 1 22");
  engine.options.max_search_time = 423;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  // Nxd4 wins the white queen, but other moves winning it are fine too: the
  // eval must stay clearly winning for Black.
  let eval = engine.get_eval().unwrap();
  assert!(eval < -900, "best move {} - eval {eval}", engine.get_best_move().unwrap());
}

#[test]
#[allow(non_snake_case)]
fn evaluate_real_game_ov5SZJLX_example() {
  // https://lichess.org/ov5SZJLX
  // Engine came up with this:
  // Depth 2 completed
  // Score for position rn2kbnr/ppp1pppp/3q4/3p4/P7/2N1P2N/1PPP1PPP/R1BbKB1R w
  // KQkq - 0 5: 21.355005 Line 0 : Eval 21.355005  - f1b5 d6c6
  // Line 1 : Eval -6.16      - e1d1 d6h2
  // Line 2 : Eval -6.4399996 - c3d1 d6h2
  // Line 3 : Eval -8.295     - f1d3 d1c2
  // Line 4 : Eval -8.605     - d2d4 d1c

  let mut engine = Engine::new(false);
  engine.set_position("rn2kbnr/ppp1pppp/3q4/3p4/P7/2N1P2N/1PPP1PPP/R1BbKB1R w KQkq - 0 5");
  engine.options.max_search_time = 6426;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(analysis.get(0).eval < -400);
}

#[ignore]
#[test]
fn test_sorting_moves_without_eval() {
  let fen = "r1bqk2r/pp3ppp/n1pbpn2/3pQ3/B3P3/5N2/PPPP1PPP/RNB1K2R w KQkq - 6 7";
  let game_state = GameState::from_fen(fen);

  let engine = Engine::new(false);
  Engine::find_move_list(&engine.cache, &game_state.board);
  let move_list = engine.cache.get_move_list(&game_state.board).unwrap();
  for m in move_list.get_moves() {
    println!("Move: {}", m);
  }

  assert_eq!(Move::from_string("e5d6"), move_list[0]);
  assert_eq!(Move::from_string("e5f6"), move_list[1]);
  assert_eq!(Move::from_string("e4d5"), move_list[2]);
  assert_eq!(Move::from_string("a4c6"), move_list[3]);
  assert_eq!(Move::from_string("e5e6"), move_list[4]);
}

#[test]
#[ignore = "known failure: eval is 350 in a drawn pawn endgame"]
fn test_drawn_pawn_and_king_endgame() {
  // From game : https://lichess.org/KHECoP9m - The bot thought it is completely winning
  let fen = "8/8/3K2k1/6p1/6P1/8/8/8 w - - 6 50";
  let game_state = GameState::from_fen(fen);

  let eval = evaluate_board(&game_state);
  println!("Eval is: {}", eval);

  let game_state_2 = GameState::from_fen("8/8/5K1k/6p1/6P1/8/8/8 b - - 11 52");
  let eval_2 = evaluate_board(&game_state_2);
  println!("Eval is: {}", eval_2);

  let mut engine = Engine::new(false);
  engine.set_position(fen);
  engine.options.max_search_time = 500;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(analysis.get(0).eval < 100, "Eval is {}", analysis.get(0).eval);
  assert!(analysis.get(0).eval > -100, "Eval is {}", analysis.get(0).eval);
}

#[test]
fn test_under_promotion_got_evaluated_better() {
  // Got this in game uPyVb71j
  //
  // [2023-11-15T10:18:28.537Z INFO  schnecken_bot::bot::state] Trying to find a
  // move for game id uPyVb71j [2023-11-15T10:18:28.537Z INFO
  // schnecken_bot::bot::state] Using 1067 ms to find a move for position
  // 8/8/4K3/7k/8/8/6Rp/8 b - - 2 58 info score cp 180 depth 5 seldepth 7 nodes
  // 14909878 time 126 multipv 1 pv h2h1r e6d5 h1d1 d5e4 d1d2 info score cp 900
  // depth 5 seldepth 7 nodes 14909878 time 126 multipv 2 pv h5h4 g2h2 h4g3 h2h1
  // info score cp 1100 depth 5 seldepth 7 nodes 14909878 time 126 multipv 3 pv
  // h2h1q bestmove h2h1r
  // Score for position 8/8/4K3/7k/8/8/6Rp/8 b - - 2 58: 1.8
  // Line 0 : Eval 1.80    @ depth 5 - h2h1r e6d5 h1d1 d5e4 d1d2
  // Line 1 : Eval 9.00    @ depth 4 - h5h4 g2h2 h4g3 h2h1
  // Line 2 : Eval 11.00   @ depth 1 - h2h1q
  // Line 3 : Eval 11.00   @ depth 4 - h2h1b g2g1 h1d5 e6d5
  // Line 4 : Eval 12.00   @ depth 4 - h2h1n g2g1 h1g3 g1g3
  // Line 5 : Eval 14.00   @ depth 3 - h5h6 g2h2 h6g7

  let queen_fen = "8/8/4K3/7k/8/8/6R1/7q w - - 0 59";
  let queen_game_state = GameState::from_fen(queen_fen);

  let rook_fen = "8/8/4K3/7k/8/8/6R1/7r w - - 0 59";
  let rook_game_state = GameState::from_fen(rook_fen);

  let queen_eval = evaluate_board(&queen_game_state);
  let rook_eval = evaluate_board(&rook_game_state);
  println!("Queen eval : {} - Rook Eval : {}", queen_eval, rook_eval);
  assert!(queen_eval < rook_eval);

  let fen = "8/8/4K3/7k/8/8/6Rp/8 b - - 2 58";
  let mut engine = Engine::new(false);
  engine.set_position(fen);
  engine.options.max_search_time = 1067;
  engine.options.multi_pv = 2;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap();
  let analysis = engine.get_analysis();
  assert!(analysis.len() >= 2);
  assert_eq!(best_move.to_string(), "h2h1q");
  assert_eq!(analysis.get(1).variation.get_first_move().unwrap().to_string(), "h2h1r");
  assert!(analysis.get(1).eval < 100);
  assert!(analysis.get(1).eval > -100);

  // Same but from the next move perspective:
  let fen = "8/8/4K3/7k/8/8/6R1/7r w - - 0 59";
  let mut engine = Engine::new(false);
  engine.set_position(fen);
  engine.options.max_search_time = 1067;
  engine.options.multi_pv = 3;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap();
  assert_ne!(best_move, Move::default());
  let analysis = engine.get_analysis();
  assert!(analysis.len() >= 3);
  assert!(analysis.get(0).eval.abs() < 40);
  assert!(analysis.get(1).eval.abs() < 40);
  assert!(analysis.get(2).eval.abs() < 40);
}

#[test]
fn test_knight_bonanza_on_real_game() {
  // [2023-11-18T16:08:38.256Z INFO  schnecken_bot::bot::state] Trying to find a
  // move for game id g5m6cPhb [2023-11-18T16:08:38.256Z INFO
  // schnecken_bot::bot::state] Using 7509 ms to find a move for position
  // r1bq1rk1/ppp2pbp/3ppnp1/3Pn3/2P1PP2/2N1B2P/PP4P1/RQ2KBNR b KQ - 0 9
  // info score cp 9 depth 4 seldepth 7 nodes 38111518 time 13 multipv 1 pv e5d7
  // g1f3 e6d5 c4d5 info score cp 65 depth 4 seldepth 7 nodes 38111518 time 13
  // multipv 2 pv e5c4 f1c4 f6g4 e3a7 info score cp 76 depth 4 seldepth 7 nodes
  // 38111518 time 13 multipv 3 pv e6d5 f4e5 d6e5 c3d5 info score cp -110 depth
  // 5 seldepth 8 nodes 38186672 time 82 multipv 1 pv e5d7 g1f3 e6d5 e4d5 f6d5
  // info score cp -59 depth 5 seldepth 8 nodes 38186672 time 82 multipv 2 pv
  // e5g4 h3g4 g6g5 h1h7 g8h7 e3a7 info score cp -58 depth 5 seldepth 8 nodes
  // 38186672 time 82 multipv 3 pv f6g4 h3g4 e6d5 h1h7 g8h7 c4d5 info score cp
  // 51 depth 6 seldepth 9 nodes 39647298 time 1481 multipv 1 pv f6g4 e3a7 d8h4
  // e1d1 a8a7 g1f3 info score cp 59 depth 6 seldepth 9 nodes 39647298 time 1481
  // multipv 2 pv e5g4 e3d2 g4h6 g1f3 e6d5 c4d5 info score cp 73 depth 6
  // seldepth 9 nodes 39647298 time 1481 multipv 3 pv e5d7 d5e6 f7e6 g1f3 d7c5
  // e4e5
  //
  // [2023-11-18T16:08:45.765Z INFO  schnecken_bot::bot::state] Playing Line 0
  // (f6g4) for GameID g5m6cPhb [2023-11-18T16:08:45.765Z INFO
  // lichess::api::game] Trying chess move f6g4 on game id g5m6cPhb - Draw
  // offer: false [2023-11-18T16:08:45.765Z DEBUG lichess::api] Lichess POST request at https://lichess.org/api/bot/game/g5m6cPhb/move/f6g4?offeringDraw=false
  // [2023-11-18T16:08:45.765Z DEBUG reqwest::connect] starting new connection: https://lichess.org/
  // [2023-11-18T16:08:45.875Z DEBUG lichess::api] Lichess post answer:
  // {"ok":true}
  let fen = "r1bq1rk1/ppp2pbp/3ppnp1/3Pn3/2P1PP2/2N1B2P/PP4P1/RQ2KBNR b KQ - 0 9";
  let mut engine = Engine::new(false);
  engine.set_position(fen);
  engine.options.max_search_time = 7509;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  // The bot played 9...Ng4?, giving a knight. Other moves keeping the knights
  // (e.g. 9...Nd7 or 9...exd5) are fine.
  assert_ne!("f6g4", best_move.to_string());
  assert_ne!("e5g4", best_move.to_string());
}

#[test]
fn real_game_was_winning() {
  // 2023-11-26T17:16:06.000Z INFO  schnecken_bot::bot::state] Trying to find a
  // move for game id VwCbe7lf [2023-11-26T17:16:06.000Z INFO
  // schnecken_bot::bot::state] Using 3627 ms to find a move for position
  // 6r1/Bkp1Nbp1/1p6/5R2/8/4bP2/PPP3PK/8 b - - 7 31 info score cp 202 depth 5
  // seldepth 8 nodes 17914126 time 267 multipv 1 pv f7e6 f5h5 g8a8 h5e5 e6a2
  // info score cp 202 depth 5 seldepth 8 nodes 17914126 time 267 multipv 2 pv
  // g8h8 h2g3 f7a2 f5e5 a2d5 info score cp 248 depth 5 seldepth 8 nodes
  // 17914126 time 267 multipv 3 pv g8f8 e7g6 f7g6 f5f8 b7a7 h2g3
  // [2023-11-26T17:16:06.719Z DEBUG lichess::api] Received keep-alive message
  // for Game State stream info score cp 248 depth 6 seldepth 9 nodes 18375657
  // time 2535 multipv 1 pv g8f8 e7g6 f7g6 f5f8 b7a7 h2g3 info score cp 298
  // depth 6 seldepth 9 nodes 18375657 time 2535 multipv 2 pv e3g1 h2g1 g8f8
  // f5f7 f8f7 a7b6 info score cp 298 depth 6 seldepth 9 nodes 18375657 time
  // 2535 multipv 3 pv e3f4 f5f4 g8h8 h2g1 h8f8 f4f7 f8f7 a7b6 bestmove g8f8
  // Score for position 6r1/Bkp1Nbp1/1p6/5R2/8/4bP2/PPP3PK/8 b - - 7 31:
  // 2.485385
  let fen = "6r1/Bkp1Nbp1/1p6/5R2/8/4bP2/PPP3PK/8 b - - 7 31";
  let mut engine = Engine::new(false);
  engine.set_position(fen);
  engine.options.max_search_time = 3000;
  engine.options.max_depth = 0;
  engine.options.multi_pv = 0;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(best_move.to_string() == "f7e6" || best_move.to_string() == "g8h8");
}

#[test]
fn chess_model_bunked_while_searching() {
  let fen = "6k1/5rp1/p6r/1p6/1BP5/P4n2/5PQP/2Rq3K w - - 0 30";
  let mut engine = Engine::new(false);
  engine.set_position(fen);
  engine.options.max_search_time = 0;
  engine.options.max_depth = 6;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap();
  let analysis = engine.get_analysis();
  assert!(!analysis.is_empty());
  assert!(best_move.to_string() == "c1d1");
}

#[ignore]
#[test]
fn king_disappeared() {
  let fen = "r1b3k1/2Bp1ppp/p1p5/2P5/3b1K2/P7/1P3rPP/4q3 w - - 2 24";
  let mut engine = Engine::new(false);
  engine.set_position(fen);
  engine.options.max_search_time = 3000;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap();
  let analysis = engine.get_analysis();
  assert_ne!(best_move, Move::default());
  assert!(!analysis.is_empty());
}

/// Moves of the game https://lichess.org/Lwrv3mnM up to 62...Ka6
#[allow(non_upper_case_globals)]
const GAME_Lwrv3mnM_MOVES: &str = "g1f3 g8f6 c2c4 b8c6 d2d4 e7e6 c1d2 d7d5 c4d5 e6d5 d1c1 c8g4 f3e5 c6d4 e5g4 f6g4 e2e3 d8e7 h2h3 e7e4 b1c3 d4c2 e1e2 e4g6 c3d5 g6a6 e2f3 g4e5 f3f4 e5g6 f4f3 a6c6 f1b5 g6h4 f3g4 h7h5 g4h4 g7g5 h4g3 f8d6 g3f3 c6b5 c1c2 b5d5 c2e4 d5e4 f3e4 e8c8 e4f5 h8e8 d2c3 d6e7 a1c1 c8b8 e3e4 h5h4 c3e5 d8d7 c1c4 d7d2 e5c7 b8a8 h1f1 d2b2 c7e5 b2a2 c4c3 a2a5 f1c1 e8b8 c3d3 f7f6 f2f4 g5f4 c1c7 e7b4 f5f6 b8f8 c7f7 f8g8 e5f4 a5b5 e4e5 a7a6 f4e3 a8b8 e5e6 b4c5 e3c5 b5c5 e6e7 c5c8 f6f5 g8g2 d3d8 g2e2 f7f8 e2e7 d8c8 b8a7 f8e8 e7h7 f5g6 h7d7 c8d8 d7d8 e8d8 a6a5 g6f5 a5a4 d8d4 b7b5 d4d3 a7b7 f5e6 b7c6 d3c3 c6b7 c3a3 b7b8 e6d6 b8a7 d6c6 a7a6";

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_Lwrv3mnM_cache_pollution() {
  // The bot keeps the same engine (and cache) for the whole game. In the
  // rook vs pawns endgame, the eval climbed to 43 (as if all the black pawns
  // were captured) while the position was about +4, and the bot then let the
  // pawns run:
  // Playing Line 3 (a3d3)  as White for GameID Lwrv3mnM - eval: 43
  // The search was saving the best eval of the parent in the cache entry of
  // each child position, and saving alpha/beta bounds as exact evals.
  let mut engine = Engine::new(false);
  engine.set_position(START_POSITION_FEN);
  engine.options.max_search_time = 5000;
  engine.options.max_depth = 20;
  let moves: Vec<&str> = GAME_Lwrv3mnM_MOVES.split(' ').collect();
  for (i, m) in moves.iter().enumerate() {
    // Search the white moves of the endgame like the bot did, filling the cache
    if i >= 106 && i % 2 == 0 {
      engine.go();
    }
    engine.apply_move(m);
  }
  assert_eq!(engine.position.to_fen(), "8/8/k1K5/1p6/p6p/R6P/8/8 w - - 12 63");
  engine.go();
  engine.print_evaluations();
  let eval = engine.get_eval().unwrap();
  // Tablebase says this is winning for white, but we are not capturing the
  // pawns anytime soon: Rook + pawn vs 3 pawns.
  assert!(eval > 100, "eval {eval} too low");
  assert!(eval < 1500, "eval {eval} too high, polluted cache?");
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_Lwrv3mnM_keep_the_win() {
  // Bot played 64. Rd5?, after which a4-a3 draws (tablebase).
  // Rd1, Rd4, Rd6 and Rd8 keep the win.
  let mut engine = Engine::new(false);
  engine.set_position("8/8/k1K5/8/pp5p/3R3P/8/8 w - - 0 64");
  engine.options.max_search_time = 5000;
  engine.options.max_depth = 20;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap().to_string();
  assert!(["d3d1", "d3d4", "d3d6", "d3d8"].contains(&best_move.as_str()),
          "{best_move} does not keep the win");
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_Lwrv3mnM_hold_the_draw() {
  // Bot played 71. Rf1?? and lost to a1=Q / b1=Q.
  // Only Rd7 (checking from the side, then perpetual) holds the draw
  // (tablebase)
  let mut engine = Engine::new(false);
  engine.set_position("8/k7/2K5/8/7p/7P/pp6/3R4 w - - 0 71");
  engine.options.max_search_time = 5000;
  engine.options.max_depth = 20;
  engine.go();
  engine.print_evaluations();
  assert_eq!(engine.get_best_move().unwrap().to_string(), "d1d7");
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_Q0UsOw1C_avoid_mate() {
  // https://lichess.org/Q0UsOw1C#99 : Bot played 50...f4?? and got mated:
  // 51. Rf6+ Kg7 52. Qe7+ Kh8 53. Rh6+ Kg8 54. Rg6+ Kh8 55. Qg7#
  // The mate is 10 plies deep, but all white moves are checks. Without check
  // extensions, the search stopped in the middle of the attack and f4 was
  // even the preferred move, up to depth 6.
  let mut engine = Engine::new(false);
  engine.set_position("2r2k2/8/P3R3/2p2pp1/7p/1P2QPb1/2P1KNq1/8 b - - 1 50");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 5;
  engine.go();
  engine.print_evaluations();
  assert_ne!(engine.get_best_move().unwrap().to_string(), "f5f4");
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_Q0UsOw1C_find_mate() {
  // Same game, after 50...f4?? White mates in 5 starting with Rf6+
  let mut engine = Engine::new(false);
  engine.set_position("2r2k2/8/P3R3/2p3p1/5p1p/1P2QPb1/2P1KNq1/8 w - - 0 51");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 5;
  engine.go();
  engine.print_evaluations();
  assert_eq!(engine.get_best_move().unwrap().to_string(), "e6f6");
  assert!(is_mate_score(engine.get_eval().unwrap()) && engine.get_eval().unwrap() > 0);
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_lrChWe6R_avoid_mate() {
  // https://lichess.org/lrChWe6R#33 : Bot played 17...Qd7? and got mated:
  // 18. Nf6+ gxf6 19. gxf6 Qd5 20. Qh6 Qg5+ 21. Qxg5+ Kf8 22. Rh8#
  // 17...Qd8 keeps an eye on f6. The mate involves quiet moves, so the eval
  // has to see that the black king is in danger (open g and h files with a
  // rook on h1, white pawn wedged on f6)
  let mut engine = Engine::new(false);
  engine.set_position("r1b1r1k1/p1n2pp1/2pqp3/1p4P1/2pPN3/P7/1P1Q1PP1/2KR1B1R b - - 4 17");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 5;
  engine.go();
  engine.print_evaluations();
  assert_ne!(engine.get_best_move().unwrap().to_string(), "d6d7");
}

#[test]
#[ignore = "known failure: plays g5g6 instead of e4f6"]
#[allow(non_snake_case)]
fn engine_search_real_game_lrChWe6R_attack_the_king() {
  // Same game, after 17...Qd7? White should go for the king with Nf6+
  let mut engine = Engine::new(false);
  engine.set_position("r1b1r1k1/p1nq1pp1/2p1p3/1p4P1/2pPN3/P7/1P1Q1PP1/2KR1B1R w - - 5 18");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 4;
  engine.go();
  engine.print_evaluations();
  assert_eq!(engine.get_best_move().unwrap().to_string(), "e4f6");
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_sodIaezB_no_rook_sacrifice() {
  // https://lichess.org/sodIaezB/black : Bot played 35...Rxf2+?! in a totally
  // winning position. The search found lines ending with a bare white king
  // (after giving away the rook and the knight for the white pawns), and
  // the +30 "bare king" bonus made them look better than keeping the pieces.
  let mut engine = Engine::new(false);
  engine.set_position("8/pp3p1p/7p/8/2kn4/6P1/1r3PK1/8 b - - 3 35");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 6;
  engine.go();
  engine.print_evaluations();
  let analysis = engine.get_analysis();
  // None of the top lines should give material away: we are a rook and a
  // knight up, the eval should reflect that and not a bare king bonus.
  for i in 0..3 {
    let line = analysis.get(i);
    assert_ne!(line.variation.get_first_move().unwrap().to_string(), "b2f2");
    assert!(line.eval < -1000 && line.eval > -2000, "Line {i} eval {}", line.eval);
  }
}

/// Moves of the game https://lichess.org/xahcEEYQ, ending in a threefold
/// repetition with White's last move c3d2
#[allow(non_upper_case_globals)]
const GAME_xahcEEYQ_MOVES: &str = "e2e4 e7e5 g1f3 b8c6 d2d4 e5d4 f3d4 g8f6 d4c6 d7c6 d1d8 e8d8 f2f3 d8e7 c1g5 c6c5 e4e5 e7e6 e5f6 c8d7 f1c4 e6f5 f6g7 f8g7 g5c1 d7a4 e1d2 g7h6 d2c3 h6g7 c3d2 g7h6 d2c3 h6g7 c3d2";

/// Engine with the game xahcEEYQ replayed from the start, up to `plies` moves,
/// so that it knows the history of the game (repetitions)
#[allow(non_snake_case)]
fn engine_for_game_xahcEEYQ(plies: usize) -> Engine {
  let mut engine = Engine::new(false);
  engine.set_position(START_POSITION_FEN);
  for m in GAME_xahcEEYQ_MOVES.split(' ').take(plies) {
    engine.apply_move(m);
  }
  engine
}

#[test]
#[allow(non_snake_case)]
fn threefold_repetition_detected_with_game_history_xahcEEYQ() {
  use crate::engine::eval::position::can_declare_draw;
  let engine = engine_for_game_xahcEEYQ(35);
  assert_eq!(engine.position.to_fen().split(' ').next(),
             Some("r6r/ppp2pbp/8/2p2k2/b1B5/5P2/PPPK2PP/RNB4R"));
  assert_eq!(2, engine.position.get_board_repetitions());
  assert_eq!(GameStatus::ThreeFoldRepetition, can_declare_draw(&engine.position));

  // One ply earlier, not a threefold yet
  let engine = engine_for_game_xahcEEYQ(34);
  assert_eq!(GameStatus::Ongoing, can_declare_draw(&engine.position));
}

#[test]
fn engine_avoids_repetition_when_better() {
  use crate::engine::eval::position::can_declare_draw;
  // White is a queen up. The kings shuffle so that the position after e1f1
  // (white king f1, black king e8, black to play) already occurred twice:
  // e1f1 would be a threefold repetition, the engine must avoid it.
  let mut engine = Engine::new(false);
  engine.set_position("4k3/pppp4/8/8/8/8/PPPP4/3Q2K1 w - - 0 1");
  for m in ["g1f1", "e8d8", "f1g1", "d8e8", "g1f1", "e8d8", "f1e1", "d8e8"] {
    engine.apply_move(m);
  }
  assert_eq!(GameStatus::Ongoing, can_declare_draw(&engine.position));
  let mut after_e1f1 = engine.position.clone();
  after_e1f1.apply_move_from_notation("e1f1");
  assert_eq!(GameStatus::ThreeFoldRepetition, can_declare_draw(&after_e1f1));

  engine.options.max_search_time = 0;
  engine.options.max_depth = 4;
  engine.go();
  engine.print_evaluations();
  assert_ne!("e1f1", engine.get_best_move().unwrap().to_string());
  assert!(engine.get_eval().unwrap() > 500);
}

#[test]
#[allow(non_snake_case)]
fn engine_takes_repetition_when_worse_xahcEEYQ() {
  // Black is a knight down, g7h6 repeats the position a third time: draw
  let mut engine = engine_for_game_xahcEEYQ(35);
  engine.options.max_search_time = 0;
  engine.options.max_depth = 3;
  engine.go();
  engine.print_evaluations();
  assert_eq!("g7h6", engine.get_best_move().unwrap().to_string());
  assert_eq!(0, engine.get_eval().unwrap());

  // That 0 comes from the repetition, it depends on the path: it must not be
  // cached for the board, where it would be reused in other lines
  let cached = engine.cache.get_eval(&engine.position.board);
  assert!(cached.is_none_or(|c| c.eval != 0), "cached {:?}", cached.map(|c| c.eval));
}

#[test]
#[allow(non_snake_case)]
fn engine_single_move_eval_sees_mate_zVGdOBiO() {
  // https://lichess.org/zVGdOBiO/black : after 21. Qf6+ the only legal move is
  // Ne7, and 22. Qxe7 is mate. With a single legal move, the engine used to
  // only evaluate the position statically (+13.7), so the bot did not see the
  // mate and did not resign.
  use crate::engine::eval::position::mate_distance_in_plies;
  let mut engine = Engine::new(false);
  engine.set_position("r1bk3r/1p1p1B2/p2P1Qn1/2p1p1Np/1P6/P7/2P2PPP/R3K2R b KQ - 1 21");
  engine.options.max_search_time = 2000;
  engine.go();
  engine.print_evaluations();
  assert_eq!("g6e7", engine.get_best_move().unwrap().to_string());
  let eval = engine.get_eval().unwrap();
  // White mates: we play Ne7, White plays Qxe7#
  assert!(eval > 0, "eval {eval}");
  assert_eq!(Some(2), mate_distance_in_plies(eval), "eval {eval}");
}

#[test]
#[allow(non_snake_case)]
fn knight_sacrifice_is_not_free_ZR6c8ZB3() {
  // https://lichess.org/ZR6c8ZB3/white : the bot sacrificed 13. Nxf7?, losing
  // a knight for a pawn. With White to play, the knight attacked by h6 cost
  // White a full pawn in the eval (a "pawn victim"), as if Black could take
  // it, so the sacrifice looked only 0.5 worse than retreating.
  use crate::engine::eval::position::evaluate_board;
  let before =
    GameState::from_fen("r3k2r/1b1nqpb1/p3pnpp/1ppp2N1/4PP2/P1NP4/1PPBB1PP/2RQ1RK1 w kq - 0 13");
  let after_sac =
    GameState::from_fen("r6r/1b1nqkb1/p3pnpp/1ppp4/4PP2/P1NP4/1PPBB1PP/2RQ1RK1 w - - 0 14");
  let (before, after_sac) = (evaluate_board(&before), evaluate_board(&after_sac));
  println!("Before the sacrifice: {before} - after 13. Nxf7 Kxf7: {after_sac}");
  assert!(before - after_sac > 100);
}

#[test]
#[ignore = "known failure: still sacrifices the knight with g5f7"]
#[allow(non_snake_case)]
fn engine_search_real_game_ZR6c8ZB3_no_piece_sacrifices() {
  // Same game: 13. Nxf7? and later 16. Bh5? (bishop sacrifice) both lost
  // about 2 pawns according to Stockfish
  for (fen, sacrifice) in
    [("r3k2r/1b1nqpb1/p3pnpp/1ppp2N1/4PP2/P1NP4/1PPBB1PP/2RQ1RK1 w kq - 0 13", "g5f7"),
     ("r3n2r/1b1nqkb1/p3p1pp/2ppP3/Pp3P2/2NP4/1PPBB1PP/2RQ1RK1 w - - 0 16", "e2h5")]
  {
    let mut engine = Engine::new(false);
    engine.set_position(fen);
    engine.options.max_search_time = 0;
    engine.options.max_depth = 5;
    engine.go();
    engine.print_evaluations();
    assert_ne!(sacrifice, engine.get_best_move().unwrap().to_string());
  }
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_Y3jUUt4g_do_not_give_the_knight() {
  // https://lichess.org/Y3jUUt4g : 6. Nxd4? Qxd4 7. Qxd4 Nxd4 just loses a
  // knight for a pawn. The square tables made 8. e4 look worth more than that.
  let mut engine = Engine::new(false);
  engine.set_position("r1bqkb1r/pp2pppp/2n2n2/2P3B1/3p4/2N2N2/PPP1PPPP/R2QKB1R w KQkq - 0 6");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 6;
  engine.go();
  engine.print_evaluations();
  let best_move = engine.get_best_move().unwrap().to_string();
  assert_ne!("f3d4", best_move);
  assert_ne!("c3e4", best_move);
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_kzc4RftG_do_not_trap_the_knight() {
  // https://lichess.org/kzc4RftG : 16... Nxa2? grabs a pawn, but the knight
  // cannot come back from a2.
  let mut engine = Engine::new(false);
  engine.set_position("4rrk1/pp3pp1/7p/1N1p1n2/1n1P4/2P4P/PP3PP1/3R1KNR b - - 0 16");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 5;
  engine.go();
  engine.print_evaluations();
  assert_ne!("b4a2", engine.get_best_move().unwrap().to_string());
}

#[test]
#[allow(non_snake_case)]
fn engine_cached_mate_distance_is_stable_MpLQFo7Y() {
  // https://lichess.org/MpLQFo7Y : after 47...Ke1, 48. Kxf3 Kf1 49. Rd1# is
  // mate in 2, but the bot shuffled its rook (48. Rd5 49. Rd8) before mating.
  // The mate distances read from the eval cache were not counted from the
  // position before the move, so each search reusing the cache of the previous
  // moves found shorter (wrong) mates and stopped at depth 1 with a random
  // "mating" move.
  use crate::engine::eval::position::{MATE, mate_distance_in_plies};
  let mut engine = Engine::new(false);
  engine.set_position("3R4/8/8/p7/8/5pK1/PP2kP2/8 w - - 0 47");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 1;

  // A previous search found that after 47. a4, White mates in 4 plies:
  // 47...Kf1 48. Re8 Kg1 49. Re1#
  let mut after_a4 = engine.position.clone();
  after_a4.apply_move_list("a2a4");
  engine.cache.set_eval(&after_a4.board, EvaluationCache { game_status: GameStatus::Ongoing,
                                                           eval:        MATE - 4,
                                                           depth:       4, });

  // Seen from before 47. a4, it is a mate in 5 plies
  engine.go();
  engine.print_evaluations();
  assert_eq!("a2a4", engine.get_best_move().unwrap().to_string());
  let eval = engine.get_eval().unwrap();
  assert_eq!(Some(5), mate_distance_in_plies(eval), "eval {eval}");
}

#[test]
fn variation_eval_string_and_depth() {
  use crate::engine::eval::position::MATE;
  use crate::engine::search_result::*;
  let mv = Move::from_string("e2e4");
  assert_eq!("1.25", VariationWithEval::new_from_move(125, mv).eval_string());
  assert_eq!("-0.05", VariationWithEval::new_from_move(-5, mv).eval_string());
  // Black mates in 3 moves (6 plies)
  assert_eq!("-299.94 (#-3)", VariationWithEval::new_from_move(-(MATE - 6), mv).eval_string());
  assert_eq!("299.99 (#1)", VariationWithEval::new_from_move(MATE - 1, mv).eval_string());

  // Each move pushed in front of the variation is one more ply searched
  let mut result = SearchResult::new(1, Color::White);
  result.update(VariationWithEval::new_from_move_with_depth(MATE - 3, 3, mv));
  result.push_move_to_variations(Move::from_string("e7e5"));
  assert_eq!(4, result.get(0).depth);
  assert_eq!(MATE - 4, result.get(0).eval);
}

#[test]
#[allow(non_snake_case)]
fn engine_search_real_game_iFTROpnC_horizon_effect() {
  // https://lichess.org/iFTROpnC#38 : after 19. Qg5 Rxd4, the c5 pawn is lost
  // (attacked by the queen, defended by nothing). The bot played 20. b4?, which
  // defends c5 but gives the b4 pawn: 20...Rxb4 and then c5 falls anyway.
  // At depth 5 (the depth reached in the game), the line ends with
  // 20. b4 Ne4 21. Qh5 Rxb4 22. Qg4, Black to move with c5 still on the board:
  // the eval counts equal material, and ...Qxc5 is past the horizon. In the
  // other lines, ...Qxc5 is already played inside the search. Searching the
  // captures at the leaves (quiescence search) will now see it.
  let mut engine = Engine::new(false);
  engine.set_position("5qk1/1p3ppp/2n1pn2/2P3Q1/3r4/8/PPP2PPP/R3R1K1 w - - 0 20");
  engine.options.max_search_time = 0;
  engine.options.max_depth = 5;
  engine.go();
  engine.print_evaluations();
  assert_ne!("b2b4", engine.get_best_move().unwrap().to_string());
}

#[test]
fn test_nodes_per_second() {
  assert_eq!(0, nodes_per_second(1000, 0));
  assert_eq!(1000, nodes_per_second(1000, 1000));
  assert_eq!(2_000_000, nodes_per_second(1_000_000, 500));
}

#[test]
fn test_uci_info_line() {
  let mut engine = Engine::new(false);
  engine.set_position("rn1qkbnr/p1p2ppp/8/1N1pNb2/8/8/PPPPPPPP/R1BQKB1R w KQkq - 1 5");
  engine.options.max_depth = 3;
  engine.go();
  let analysis = engine.get_analysis();
  let best = &analysis.variations[0];

  engine.options.multi_pv = 1;
  let line = engine.uci_info_line(0, best, 1500, 42);
  assert!(line.starts_with("info depth 3 seldepth "), "{line}");
  assert!(!line.contains("multipv"), "{line}");
  let nps = nodes_per_second(engine.get_nodes_visited(), 1500);
  assert!(line.contains(&format!(" nps {nps} hashfull 42 time 1500 pv{}", best.variation)),
          "{line}");
  assert!(line.contains(" time 1500 pv ") && !line.ends_with(' '), "{line}");

  engine.options.multi_pv = 3;
  let line = engine.uci_info_line(1, &analysis.variations[1], 1500, 42);
  assert!(line.contains(" multipv 2 score "), "{line}");
  // Every token is separated by exactly one space
  assert!(!line.contains("  "), "{line}");
}
