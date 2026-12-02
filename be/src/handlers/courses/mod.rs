pub mod create;
pub mod delete;
pub mod get;
pub mod list;
pub mod update;

use axum::http::StatusCode;

use crate::handlers::error::{err_response, ApiError};

const VALID_CATEGORIES: &[&str] = &["Design", "Development", "Marketing", "Data"];
const VALID_LEVELS: &[&str] = &["Beginner", "Intermediate", "Advanced"];
const VALID_PROGRESS: &[&str] = &["not_started", "in_progress", "completed"];

pub fn validate_category(category: &str) -> Result<(), ApiError> {
    if VALID_CATEGORIES.contains(&category) {
        Ok(())
    } else {
        Err(err_response(
            StatusCode::BAD_REQUEST,
            format!("Invalid category '{category}'. Expected: Design, Development, Marketing, Data"),
        ))
    }
}

pub fn validate_level(level: &str) -> Result<(), ApiError> {
    if VALID_LEVELS.contains(&level) {
        Ok(())
    } else {
        Err(err_response(
            StatusCode::BAD_REQUEST,
            format!("Invalid level '{level}'. Expected: Beginner, Intermediate, Advanced"),
        ))
    }
}

pub fn validate_progress(progress: &str) -> Result<(), ApiError> {
    if VALID_PROGRESS.contains(&progress) {
        Ok(())
    } else {
        Err(err_response(
            StatusCode::BAD_REQUEST,
            format!("Invalid progress '{progress}'. Expected: not_started, in_progress, completed"),
        ))
    }
}
