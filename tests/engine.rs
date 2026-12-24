use chess_lambda::{
    bot::{
        engine::Engine,
        heuristics::{DRAW_SCORE, LOSS_SCORE, WIN_SCORE, heuristic},
    },
    types::{BotModel, GameOver, MoveGenerationData},
    utils::{game_over, parse_position},
};
use shakmaty::{Chess, Color, Position};

#[test]
fn start_position_heuristic_is_symmetric() {
    let start = Chess::default();
    assert_eq!(heuristic(&start, Color::White, 0), DRAW_SCORE);
    assert_eq!(heuristic(&start, Color::Black, 0), DRAW_SCORE);
}

#[test]
fn material_advantage_flips_sign_by_bot_colour() {
    let pos = parse_position("4k3/8/8/8/8/8/3Q4/4K3 w - - 0 1").unwrap();
    let white_score = heuristic(&pos, Color::White, 0);
    let black_score = heuristic(&pos, Color::Black, 0);

    assert!(white_score > DRAW_SCORE);
    assert_eq!(black_score, -white_score);
}

#[test]
fn terminal_positions_have_expected_scores() {
    // Fool's mate: White is checkmated.
    let checkmate =
        parse_position("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
    assert_eq!(game_over(&checkmate), Some(GameOver::Black));
    assert_eq!(heuristic(&checkmate, Color::White, 0), LOSS_SCORE);
    assert_eq!(heuristic(&checkmate, Color::Black, 0), WIN_SCORE);

    // Checkmate on the 100th halfmove still counts as checkmate rather than 50-move draw.
    let checkmate_on_100th =
        parse_position("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 100 52").unwrap();
    assert_eq!(game_over(&checkmate_on_100th), Some(GameOver::Black));
    assert_eq!(heuristic(&checkmate_on_100th, Color::Black, 0), WIN_SCORE);

    // Stalemate: Black to move with no legal moves (including on the 100th halfmove).
    let stalemate = parse_position("7k/5Q2/6K1/8/8/8/8/8 b - - 100 51").unwrap();
    assert_eq!(game_over(&stalemate), Some(GameOver::Stalemate));
    assert_eq!(heuristic(&stalemate, Color::White, 0), DRAW_SCORE);
    assert_eq!(heuristic(&stalemate, Color::Black, 0), DRAW_SCORE);

    // Insufficient material (K vs K, K+B vs K, K+N vs K).
    for fen in [
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/2B5/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/2N5/8/4K3 w - - 0 1",
    ] {
        let pos = parse_position(fen).unwrap();
        assert_eq!(game_over(&pos), Some(GameOver::InsufficientMaterial));
        assert_eq!(heuristic(&pos, Color::White, 0), DRAW_SCORE);
        assert_eq!(heuristic(&pos, Color::Black, 0), DRAW_SCORE);
    }

    // 50-move rule triggers at 100 halfmoves, not 99.
    let ninety_nine = parse_position("4k3/8/8/8/8/8/8/R3K3 w - - 99 50").unwrap();
    assert_eq!(game_over(&ninety_nine), None);

    let fifty_move_draw = parse_position("4k3/8/8/8/8/8/8/R3K3 w - - 100 51").unwrap();
    assert_eq!(game_over(&fifty_move_draw), Some(GameOver::FiftyMoveRule));
    assert_eq!(heuristic(&fifty_move_draw, Color::White, 0), DRAW_SCORE);
    assert_eq!(heuristic(&fifty_move_draw, Color::Black, 0), DRAW_SCORE);
}

#[test]
fn mate_distance_scoring_prefers_faster_win_and_slower_loss() {
    let checkmate =
        parse_position("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
    let queen_up = parse_position("4k3/8/8/8/8/8/3Q4/4K3 w - - 0 1").unwrap();
    let non_terminal_win = heuristic(&queen_up, Color::White, 0);
    let non_terminal_loss = heuristic(&queen_up, Color::Black, 0);

    let fast_win = heuristic(&checkmate, Color::Black, 1);
    let slow_win = heuristic(&checkmate, Color::Black, 3);
    let deepest_win = heuristic(&checkmate, Color::Black, u8::MAX);
    assert_eq!(fast_win, WIN_SCORE - 1);
    assert_eq!(slow_win, WIN_SCORE - 3);
    assert!(fast_win > slow_win);
    assert!(slow_win > deepest_win);
    assert!(deepest_win > non_terminal_win);
    assert!(fast_win < MoveGenerationData::best_evaluation().evaluation);

    let fast_loss = heuristic(&checkmate, Color::White, 2);
    let slow_loss = heuristic(&checkmate, Color::White, 4);
    let deepest_loss = heuristic(&checkmate, Color::White, u8::MAX);
    assert_eq!(fast_loss, LOSS_SCORE + 2);
    assert_eq!(slow_loss, LOSS_SCORE + 4);
    assert!(slow_loss > fast_loss);
    assert!(deepest_loss > slow_loss);
    assert!(deepest_loss < non_terminal_loss);
    assert!(fast_loss > MoveGenerationData::worst_evaluation().evaluation);
}

#[test]
fn engine_prefers_faster_mate_and_delays_forced_loss() {
    // White has many mate-in-2 waiting moves (Ra2, Rb2, Re1, etc.), plus a unique mate-in-1 (Rh2#).
    let faster_mate_fen = "7k/5K2/4p1P1/4P3/1p6/8/4R3/8 w - - 0 1";
    for model in [
        BotModel::Beginner,
        BotModel::Intermediate,
        BotModel::Advanced,
    ] {
        let pos = parse_position(faster_mate_fen).unwrap();
        let best = Engine::new(pos, model)
            .best_move()
            .expect("expected mating move");
        assert_eq!(best.uci_move, "e2h2");
        assert_eq!(best.san_move, "Rh2#");
    }

    // Black is in check with only two legal moves: Ka7 (mated immediately via Ra8#) or Bc8 (delays mate by a move).
    let forced_loss_fen = "1k1R4/1P6/2K5/5b2/8/8/8/8 b - - 0 1";
    for model in [BotModel::Intermediate, BotModel::Advanced] {
        let pos = parse_position(forced_loss_fen).unwrap();
        let best = Engine::new(pos, model)
            .best_move()
            .expect("expected delaying move");
        assert_eq!(best.uci_move, "f5c8");
        assert_eq!(best.san_move, "Bc8");
    }
}

#[test]
fn engine_finds_mate_in_one_across_all_models() {
    let fen = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

    for model in [
        BotModel::Beginner,
        BotModel::Intermediate,
        BotModel::Advanced,
    ] {
        let pos = parse_position(fen).unwrap();
        let best = Engine::new(pos, model)
            .best_move()
            .expect("expected a legal move");

        assert_eq!(best.uci_move, "a1a8");
        assert_eq!(best.san_move, "Ra8#");
        assert!(best.resulting_position.is_checkmate());
    }
}

#[test]
fn engine_finds_mate_in_two() {
    // 1. Qxe8+ Rxe8 2. Rxe8#
    let pos = parse_position("r3r1k1/5ppp/8/8/8/8/4Q3/4R1K1 w - - 0 1").unwrap();
    let first = Engine::new(pos, BotModel::Intermediate)
        .best_move()
        .expect("expected a legal move");
    assert_eq!(first.uci_move, "e2e8");
    assert_eq!(first.san_move, "Qxe8+");

    let replies = first.resulting_position.legal_moves();
    assert_eq!(replies.len(), 1);

    let mut after_reply = first.resulting_position.clone();
    after_reply.play_unchecked(replies[0]);

    let second = Engine::new(after_reply, BotModel::Intermediate)
        .best_move()
        .expect("expected mating move");
    assert_eq!(second.uci_move, "e1e8");
    assert_eq!(second.san_move, "Rxe8#");
    assert!(second.resulting_position.is_checkmate());
}

#[test]
fn engine_returns_none_when_game_is_over() {
    for fen in [
        // Checkmate
        "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3",
        // Stalemate
        "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1",
        // Insufficient material
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
        // 50-move rule
        "4k3/8/8/8/8/8/8/R3K3 w - - 100 51",
    ] {
        let pos = parse_position(fen).unwrap();
        assert!(
            Engine::new(pos, BotModel::Intermediate)
                .best_move()
                .is_none(),
            "expected None for terminal FEN: {fen}"
        );
    }
}
