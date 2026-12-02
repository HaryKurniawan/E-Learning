use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use sea_orm::{ColumnTrait, Condition, EntityTrait, QueryFilter, QueryOrder};
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    entities::task::{self, Entity as Task},
    handlers::{
        error::{err_response, ApiResult},
        tasks::validate_status,
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct TaskQuery {
    pub status: Option<String>,
    pub q: Option<String>,
}

pub async fn list_tasks(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<TaskQuery>,
) -> ApiResult<Json<Vec<task::Model>>> {
    let mut select = Task::find().filter(task::Column::UserId.eq(auth_user.id));

    if let Some(status) = query.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        validate_status(status)?;
        select = select.filter(task::Column::Status.eq(status));
    }

    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        select = select.filter(
            Condition::any()
                .add(task::Column::Title.like(&pattern))
                .add(task::Column::Description.like(&pattern)),
        );
    }

    let tasks = select
        .order_by_desc(task::Column::UpdatedAt)
        .order_by_desc(task::Column::Id)
        .all(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(tasks))
}
