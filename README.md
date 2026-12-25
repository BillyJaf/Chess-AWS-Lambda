# Chess Backend Lambda

A serverless Rust chess engine and HTTP JSON API built for AWS Lambda.

Pairs with the TypeScript/React frontend at [BillyJaf/Chess-Frontend-v1](https://github.com/BillyJaf/Chess-Frontend-v1).

## Overview

This service exposes stateless HTTP endpoints for validating positions, generating legal moves (in both UCI and SAN notation), and computing engine responses from a [FEN](https://en.wikipedia.org/wiki/Forsyth%E2%80%93Edwards_Notation) string.

Key design choices:

- **Single-crate chess core (`shakmaty`):** Strict FEN parsing, bitboard legal move generation, copy-make search, and infallible UCI/SAN formatting without string round-tripping.
- **Model routing & alpha-beta search:** `POST /best_move` requires a `model` tier (`beginner`, `intermediate`, or `advanced`) dispatched through separate model entrypoints — currently backed by alpha-beta pruned minimax with mate-distance scoring at depths 2, 4, and 6 respectively.
- **Piece-square evaluation:** Material & phase-aware Piece-Square Tables (early-game vs. endgame king tables) adapted from the [Simplified Evaluation Function](https://www.chessprogramming.org/Simplified_Evaluation_Function).
- **Lambda-tuned runtime:** Single-threaded Tokio (`flavor = "current_thread"`), structured request logging via `tracing` for CloudWatch Logs, and an LTO/stripped release profile targeting small binaries and fast cold starts.

## Repository Layout

```text
├── src/
│   ├── main.rs               # Thin AWS Lambda entrypoint (tracing + lambda_http)
│   ├── lib.rs                # HTTP router, JSON helpers, structured request logging
│   ├── types.rs              # Engine search types and API request/response DTOs
│   ├── utils.rs              # FEN parsing/serialisation and legal move expansion
│   ├── bot/
│   │   ├── engine.rs         # Model routing and alpha-beta search engine
│   │   └── heuristics.rs     # Material and piece-square table evaluation
│   └── handlers/
│       ├── health_check.rs   # GET  /health_check
│       ├── validate_fen.rs   # POST /validate_fen
│       ├── legal_moves.rs    # POST /legal_moves
│       └── best_move.rs      # POST /best_move
└── tests/
    ├── api.rs                # HTTP router and error contract integration tests
    └── engine.rs             # Heuristic symmetry, ordering, and mate-in-1/2 tests
```

## Local Development & Building

### Test, Format & Lint

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

### Run Locally & Package for AWS Lambda

Install [cargo-lambda](https://www.cargo-lambda.info/guide/installation.html):

```powershell
# Windows (WinGet, Scoop, or pip)
winget install CargoLambda.CargoLambda
# scoop bucket add cargo-lambda https://github.com/cargo-lambda/scoop-cargo-lambda; scoop install cargo-lambda/cargo-lambda
# pip install cargo-lambda
```

Run the local emulator or build a release artefact:

```bash
# Local HTTP emulator at http://localhost:9000 (--release recommended for fast search)
# Routes are served at the root (e.g. http://localhost:9000/health_check), matching
# the Chess-Frontend-v1 Vite dev proxy default. Compiles lazily on the first request.
cargo lambda watch --release

# Optimised release build for AWS Lambda (Graviton2 / ARM64)
cargo lambda build --release --arm64
```

### Local Sanity Checks (PowerShell)

While `cargo lambda watch --release` is running:

```powershell
$base = "http://localhost:9000"

# GET /health_check
Invoke-RestMethod -Method Get -Uri "$base/health_check" | ConvertTo-Json

# POST /validate_fen (valid & invalid)
$start = @{ fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1" } | ConvertTo-Json
Invoke-RestMethod -Method Post -Uri "$base/validate_fen" -ContentType "application/json" -Body $start | ConvertTo-Json

$bad = @{ fen = "not-a-fen" } | ConvertTo-Json
Invoke-RestMethod -Method Post -Uri "$base/validate_fen" -ContentType "application/json" -Body $bad | ConvertTo-Json

# POST /legal_moves (20 moves from starting position)
$legal = Invoke-RestMethod -Method Post -Uri "$base/legal_moves" -ContentType "application/json" -Body $start
"game_over=$($legal.game_over), count=$($legal.legal_moves.Count)"

# POST /best_move (mate-in-1 -> Ra8#)
$mate = @{ fen = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1"; model = "intermediate" } | ConvertTo-Json
Invoke-RestMethod -Method Post -Uri "$base/best_move" -ContentType "application/json" -Body $mate | ConvertTo-Json -Depth 4
```

## API Reference

All responses return `Content-Type: application/json`.

| Method | Path | Description |
|---|---|---|
| `GET` | `/health_check` | Service liveness check |
| `POST` | `/validate_fen` | Validate a FEN string (always returns `200` on valid JSON) |
| `POST` | `/legal_moves` | Return all legal moves and resulting states from a FEN |
| `POST` | `/best_move` | Compute the engine's best move and opponent follow-up states |

### Shared Error Responses

All non-`200` responses return a uniform JSON body `{ "error": "<message>" }`:

| Status | Meaning |
|---|---|
| `400 Bad Request` | Malformed JSON body, invalid FEN, or no legal moves on `/best_move` |
| `404 Not Found` | Unknown route |
| `405 Method Not Allowed` | Known route invoked with an unsupported HTTP method |

### Shared Types

- `GameOver`: `"White"` | `"Black"` | `"Stalemate"` | `"InsufficientMaterial"` | `"FiftyMoveRule"` (`null` when the game is ongoing; threefold repetition is out of scope for a stateless single-FEN API)
- `ResultingGameState`:
  ```json
  {
    "uci_move": "h3h4",
    "san_move": "h4",
    "resulting_fen": "k7/8/8/8/7P/8/8/K7 b - - 0 1",
    "game_over": null
  }
  ```

---

### `GET /health_check`

**Response (`200 OK`):**
```json
{
  "status": "ok"
}
```

---

### `POST /validate_fen`

**Request:**
```json
{
  "fen": "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
}
```

**Response (`200 OK`):**
```json
{
  "valid": true,
  "error": null
}
```

```json
{
  "valid": false,
  "error": "invalid fen"
}
```

---

### `POST /legal_moves`

**Request:**
```json
{
  "fen": "k7/8/8/8/8/7P/8/K7 w - - 0 1"
}
```

**Response (`200 OK`):** returns `game_over` (`Option<GameOver>`) and `legal_moves` (`Vec<ResultingGameState>`).

<details>
<summary>Example response</summary>

```json
{
  "game_over": null,
  "legal_moves": [
    {
      "uci_move": "h3h4",
      "san_move": "h4",
      "resulting_fen": "k7/8/8/8/7P/8/8/K7 b - - 0 1",
      "game_over": null
    },
    {
      "uci_move": "a1b1",
      "san_move": "Kb1",
      "resulting_fen": "k7/8/8/8/8/7P/8/1K6 b - - 1 1",
      "game_over": null
    },
    {
      "uci_move": "a1a2",
      "san_move": "Ka2",
      "resulting_fen": "k7/8/8/8/8/7P/K7/8 b - - 1 1",
      "game_over": null
    },
    {
      "uci_move": "a1b2",
      "san_move": "Kb2",
      "resulting_fen": "k7/8/8/8/8/7P/1K6/8 b - - 1 1",
      "game_over": null
    }
  ]
}
```

</details>

---

### `POST /best_move`

**Request:** requires `fen` (`String`) and `model` (`"beginner"` | `"intermediate"` | `"advanced"`, currently depths `2` / `4` / `6`):
```json
{
  "fen": "k7/8/8/8/8/8/6P1/K7 b - - 0 1",
  "model": "intermediate"
}
```

**Response (`200 OK`):** returns `game_over`, `uci_move`, `san_move`, `resulting_fen`, and `resulting_legal_moves` (`Vec<ResultingGameState>`). Returns `400 Bad Request` with `{ "error": "No Legal Moves." }` if the game is already over (checkmate, stalemate, insufficient material, or 50-move rule).

<details>
<summary>Example response</summary>

```json
{
  "game_over": null,
  "uci_move": "a8b7",
  "san_move": "Kb7",
  "resulting_fen": "8/1k6/8/8/8/8/6P1/K7 w - - 1 2",
  "resulting_legal_moves": [
    {
      "uci_move": "g2g3",
      "san_move": "g3",
      "resulting_fen": "8/1k6/8/8/8/6P1/8/K7 b - - 0 2",
      "game_over": null
    },
    {
      "uci_move": "g2g4",
      "san_move": "g4",
      "resulting_fen": "8/1k6/8/8/6P1/8/8/K7 b - - 0 2",
      "game_over": null
    },
    {
      "uci_move": "a1b1",
      "san_move": "Kb1",
      "resulting_fen": "8/1k6/8/8/8/8/6P1/1K6 b - - 2 2",
      "game_over": null
    },
    {
      "uci_move": "a1a2",
      "san_move": "Ka2",
      "resulting_fen": "8/1k6/8/8/8/8/K5P1/8 b - - 2 2",
      "game_over": null
    },
    {
      "uci_move": "a1b2",
      "san_move": "Kb2",
      "resulting_fen": "8/1k6/8/8/8/8/1K4P1/8 b - - 2 2",
      "game_over": null
    }
  ]
}
```

</details>
