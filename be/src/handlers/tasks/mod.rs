pub mod create;
pub mod delete;
pub mod get;
pub mod list;
pub mod update;

use axum::http::StatusCode;

use crate::handlers::error::{err_response, ApiError};

const VALID_STATUSES: &[&str] = &["todo", "in_progress", "done"];
const VALID_PRIORITIES: &[&str] = &["low", "medium", "high"];

pub fn validate_status(status: &str) -> Result<(), ApiError> {
    if VALID_STATUSES.contains(&status) {
        Ok(())
    } else {
        Err(err_response(
            StatusCode::BAD_REQUEST,
            format!("Invalid status '{status}'. Expected one of: todo, in_progress, done"),
        ))
    }
}

pub fn validate_priority(priority: &str) -> Result<(), ApiError> {
    if VALID_PRIORITIES.contains(&priority) {
        Ok(())
    } else {
        Err(err_response(
            StatusCode::BAD_REQUEST,
            format!("Invalid priority '{priority}'. Expected one of: low, medium, high"),
        ))
    }
}
