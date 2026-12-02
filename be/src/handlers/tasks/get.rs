use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{
    auth::AuthUser,
    entities::task::{self, Entity as Task},
    handlers::error::{err_response, ApiResult},
    state::AppState,
};

pub async fn get_task(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> ApiResult<Json<task::Model>> {
    let task = Task::find_by_id(id)
        .filter(task::Column::UserId.eq(auth_user.id))
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| err_response(StatusCode::NOT_FOUND, format!("Task {id} not found")))?;

    Ok(Json(task))
}
