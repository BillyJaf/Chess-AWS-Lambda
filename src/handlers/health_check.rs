use crate::types::HealthResponse;

pub fn health_check() -> HealthResponse {
    HealthResponse {
        status: String::from("ok"),
    }
}
