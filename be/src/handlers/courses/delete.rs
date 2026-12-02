use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use sea_orm::EntityTrait;

use crate::{
    auth::AuthUser,
    entities::course::Entity as Course,
    handlers::error::{err_response, ApiResult},
    state::AppState,
};

pub async fn delete_course(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> ApiResult<StatusCode> {
    let existing = Course::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| err_response(StatusCode::NOT_FOUND, format!("Course {id} not found")))?;

    let can_delete =
        auth_user.is_admin() || (auth_user.is_instructor() && existing.user_id == auth_user.id);

    if !can_delete {
        return Err(err_response(
            StatusCode::FORBIDDEN,
            "Hanya Admin atau Pemateri pemilik kelas yang dapat menghapus kelas ini",
        ));
    }

    Course::delete_by_id(id)
        .exec(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
