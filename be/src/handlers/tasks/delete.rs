use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{
    auth::AuthUser,
    entities::task::{self, Entity as Task},
    handlers::error::{err_response, ApiResult},
    state::AppState,
};

pub async fn delete_task(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> ApiResult<StatusCode> {
    let result = Task::delete_many()
        .filter(task::Column::Id.eq(id))
        .filter(task::Column::UserId.eq(auth_user.id))
        .exec(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if result.rows_affected == 0 {
        return Err(err_response(StatusCode::NOT_FOUND, format!("Task {id} not found")));
    }

    Ok(StatusCode::NO_CONTENT)
}
