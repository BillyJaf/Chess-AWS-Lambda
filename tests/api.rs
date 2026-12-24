use chess_lambda::handler;
use lambda_http::{
    Body,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};

const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const FOOLS_MATE_FEN: &str = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";

async fn send(method: &str, path: &str, body: Body) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(path)
        .body(body)
        .unwrap();

    let res = handler(req).await.expect("handler should not fail");
    assert_eq!(
        res.headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("application/json")
    );

    let json: Value = serde_json::from_slice(res.body()).expect("response should be valid JSON");
    (res.status(), json)
}

#[tokio::test]
async fn health_check_returns_ok() {
    let (status, body) = send("GET", "/health_check", Body::Empty).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "status": "ok" }));
}

#[tokio::test]
async fn validate_fen_handles_valid_and_invalid_positions() {
    let (status, body) = send(
        "POST",
        "/validate_fen",
        Body::from(json!({ "fen": START_FEN }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "valid": true, "error": null }));

    let (status, body) = send(
        "POST",
        "/validate_fen",
        Body::from(json!({ "fen": "not-a-fen" }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["valid"], json!(false));
    assert!(body["error"].is_string());
}

#[tokio::test]
async fn legal_moves_returns_20_moves_from_start_position() {
    let (status, body) = send(
        "POST",
        "/legal_moves",
        Body::from(json!({ "fen": START_FEN }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["game_over"], Value::Null);
    assert_eq!(body["legal_moves"].as_array().unwrap().len(), 20);
}

#[tokio::test]
async fn legal_moves_rejects_invalid_fen() {
    let (status, body) = send(
        "POST",
        "/legal_moves",
        Body::from(json!({ "fen": "invalid" }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].is_string());
}

#[tokio::test]
async fn best_move_returns_move_and_rejects_finished_game() {
    for model in ["beginner", "intermediate", "advanced"] {
        let (status, body) = send(
            "POST",
            "/best_move",
            Body::from(
                json!({
                    "fen": "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1",
                    "model": model
                })
                .to_string(),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["uci_move"], json!("a1a8"));
        assert_eq!(body["san_move"], json!("Ra8#"));
        assert_eq!(body["game_over"], json!("White"));
        assert_eq!(body["resulting_legal_moves"], json!([]));
    }

    let (status, body) = send(
        "POST",
        "/best_move",
        Body::from(json!({ "fen": FOOLS_MATE_FEN, "model": "intermediate" }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({ "error": "No Legal Moves." }));
}

#[tokio::test]
async fn draw_rules_are_reported_and_rejected_on_best_move() {
    // Insufficient material: reported on /legal_moves, rejected with 400 on /best_move.
    let insufficient_fen = "4k3/8/8/8/8/2B5/8/4K3 w - - 0 1";
    let (status, body) = send(
        "POST",
        "/legal_moves",
        Body::from(json!({ "fen": insufficient_fen }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["game_over"], json!("InsufficientMaterial"));

    let (status, body) = send(
        "POST",
        "/best_move",
        Body::from(json!({ "fen": insufficient_fen, "model": "beginner" }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({ "error": "No Legal Moves." }));

    // 50-move rule (100 halfmoves): reported on /legal_moves, rejected with 400 on /best_move.
    let fifty_move_fen = "4k3/8/8/8/8/8/8/R3K3 w - - 100 51";
    let (status, body) = send(
        "POST",
        "/legal_moves",
        Body::from(json!({ "fen": fifty_move_fen }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["game_over"], json!("FiftyMoveRule"));

    let (status, body) = send(
        "POST",
        "/best_move",
        Body::from(json!({ "fen": fifty_move_fen, "model": "beginner" }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({ "error": "No Legal Moves." }));

    // At 99 halfmoves, the position is still ongoing, and quiet resulting moves report FiftyMoveRule.
    let ninety_nine_fen = "4k3/8/8/8/8/8/8/R3K3 w - - 99 50";
    let (status, body) = send(
        "POST",
        "/legal_moves",
        Body::from(json!({ "fen": ninety_nine_fen }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["game_over"], Value::Null);
    let ra2 = body["legal_moves"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["uci_move"] == "a1a2")
        .expect("expected Ra2 in legal_moves");
    assert_eq!(ra2["game_over"], json!("FiftyMoveRule"));

    // Capturing the last piece into K vs K reports InsufficientMaterial on /best_move.
    let capture_into_draw_fen = "4k3/8/8/8/8/8/r7/1K6 w - - 0 1";
    let (status, body) = send(
        "POST",
        "/best_move",
        Body::from(json!({ "fen": capture_into_draw_fen, "model": "intermediate" }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["uci_move"], json!("b1a2"));
    assert_eq!(body["game_over"], json!("InsufficientMaterial"));
}

#[tokio::test]
async fn best_move_requires_valid_model() {
    let (status, body) = send(
        "POST",
        "/best_move",
        Body::from(json!({ "fen": START_FEN }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .starts_with("Invalid request body:")
    );

    let (status, body) = send(
        "POST",
        "/best_move",
        Body::from(json!({ "fen": START_FEN, "model": "grandmaster" }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .starts_with("Invalid request body:")
    );
}

#[tokio::test]
async fn malformed_json_returns_400_error_object() {
    let (status, body) = send("POST", "/legal_moves", Body::from("{bad json")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .starts_with("Invalid request body:")
    );
}

#[tokio::test]
async fn wrong_method_returns_405_and_unknown_route_returns_404() {
    let (status, body) = send("GET", "/best_move", Body::Empty).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body, json!({ "error": "Method Not Allowed" }));

    let (status, body) = send("GET", "/unknown", Body::Empty).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "error": "Not Found" }));
}
