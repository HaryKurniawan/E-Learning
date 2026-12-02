use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::EntityTrait;

use crate::{
    auth::AuthUser,
    entities::course::{self, Entity as Course},
    handlers::error::{err_response, ApiResult},
    state::AppState,
};

pub async fn get_course(
    _auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> ApiResult<Json<course::Model>> {
    let item = Course::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| err_response(StatusCode::NOT_FOUND, format!("Course {id} not found")))?;

    Ok(Json(item))
}
