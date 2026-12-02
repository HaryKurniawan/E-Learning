use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, Set};
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    entities::task,
    handlers::{
        error::{err_response, ApiResult},
        tasks::{validate_priority, validate_status},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateTaskPayload {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status: Option<String>,
    pub priority: Option<String>,
}

pub async fn create_task(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateTaskPayload>,
) -> ApiResult<(StatusCode, Json<task::Model>)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(err_response(StatusCode::BAD_REQUEST, "Title cannot be empty"));
    }

    let status = payload.status.unwrap_or_else(|| "todo".to_string());
    validate_status(&status)?;

    let priority = payload.priority.unwrap_or_else(|| "medium".to_string());
    validate_priority(&priority)?;

    let now = Utc::now();
    let active_model = task::ActiveModel {
        user_id: Set(auth_user.id),
        title: Set(title),
        description: Set(payload.description.trim().to_string()),
        status: Set(status),
        priority: Set(priority),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    };

    let created = active_model
        .insert(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(created)))
}
