use std::time::Instant;

use lambda_http::{Body, Error, Request, Response, http::StatusCode, tracing};
use serde::{Serialize, de::DeserializeOwned};

use crate::types::{BestMoveInput, FenInput, ResponseError};

pub mod bot;
pub mod handlers;
pub mod types;
pub mod utils;

fn json_response<T: Serialize>(status: StatusCode, body: &T) -> Result<Response<Body>, Error> {
    Ok(Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(serde_json::to_string(body)?.into())?)
}

fn error_response(status: StatusCode, message: impl Into<String>) -> Result<Response<Body>, Error> {
    json_response(
        status,
        &ResponseError {
            error: message.into(),
        },
    )
}

fn result_response<T: Serialize>(
    result: Result<T, ResponseError>,
) -> Result<Response<Body>, Error> {
    match result {
        Ok(body) => json_response(StatusCode::OK, &body),
        Err(err) => json_response(StatusCode::BAD_REQUEST, &err),
    }
}

fn parse_json<T: DeserializeOwned>(req: &Request) -> Result<T, ResponseError> {
    serde_json::from_slice(req.body()).map_err(|e| ResponseError {
        error: format!("Invalid request body: {e}"),
    })
}

pub async fn handler(req: Request) -> Result<Response<Body>, Error> {
    let start = Instant::now();
    let method = req.method().clone();
    let path = req.uri().path().to_owned();

    let response = match (method.as_str(), path.as_str()) {
        ("GET", "/health_check") => {
            json_response(StatusCode::OK, &handlers::health_check::health_check())
        }

        ("POST", "/best_move") => match parse_json::<BestMoveInput>(&req) {
            Ok(input) => result_response(handlers::best_move::best_move(&input.fen, input.model)),
            Err(err) => json_response(StatusCode::BAD_REQUEST, &err),
        },

        ("POST", "/legal_moves") => match parse_json::<FenInput>(&req) {
            Ok(input) => result_response(handlers::legal_moves::legal_moves(&input.fen)),
            Err(err) => json_response(StatusCode::BAD_REQUEST, &err),
        },

        ("POST", "/validate_fen") => match parse_json::<FenInput>(&req) {
            Ok(input) => json_response(
                StatusCode::OK,
                &handlers::validate_fen::validate_fen(&input.fen),
            ),
            Err(err) => json_response(StatusCode::BAD_REQUEST, &err),
        },

        (_, "/health_check" | "/best_move" | "/legal_moves" | "/validate_fen") => {
            error_response(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed")
        }

        _ => error_response(StatusCode::NOT_FOUND, "Not Found"),
    };

    if let Ok(ref res) = response {
        tracing::info!(
            method = %method,
            path = %path,
            status = res.status().as_u16(),
            elapsed_ms = start.elapsed().as_millis(),
            "handled request"
        );
    }

    response
}
