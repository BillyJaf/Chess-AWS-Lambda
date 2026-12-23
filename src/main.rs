use lambda_http::{Body, Error, Request, Response, http::StatusCode, run, service_fn, tracing};
use serde::{Serialize, de::DeserializeOwned};

use crate::types::{FenInput, ResponseError};

mod bot;
mod handlers;
mod types;
mod utils;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    run(service_fn(handler)).await
}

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

async fn handler(req: Request) -> Result<Response<Body>, Error> {
    match (req.method().as_str(), req.uri().path()) {
        ("GET", "/health_check") => {
            json_response(StatusCode::OK, &handlers::health_check::health_check())
        }

        ("POST", "/best_move") => match parse_json::<FenInput>(&req) {
            Ok(input) => result_response(handlers::best_move::best_move(&input.fen)),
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
    }
}
