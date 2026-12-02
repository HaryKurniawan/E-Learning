use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    entities::task::{self, Entity as Task},
    handlers::{
        error::{err_response, ApiResult},
        tasks::{validate_priority, validate_status},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct UpdateTaskPayload {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
}

pub async fn update_task(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateTaskPayload>,
) -> ApiResult<Json<task::Model>> {
    let existing = Task::find_by_id(id)
        .filter(task::Column::UserId.eq(auth_user.id))
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| err_response(StatusCode::NOT_FOUND, format!("Task {id} not found")))?;

    let mut active: task::ActiveModel = existing.into();

    if let Some(title) = payload.title {
        let trimmed = title.trim().to_string();
        if trimmed.is_empty() {
            return Err(err_response(StatusCode::BAD_REQUEST, "Title cannot be empty"));
        }
        active.title = Set(trimmed);
    }

    if let Some(description) = payload.description {
        active.description = Set(description.trim().to_string());
    }

    if let Some(status) = payload.status {
        validate_status(&status)?;
        active.status = Set(status);
    }

    if let Some(priority) = payload.priority {
        validate_priority(&priority)?;
        active.priority = Set(priority);
    }

    active.updated_at = Set(Utc::now());

    let updated = active
        .update(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(updated))
}
