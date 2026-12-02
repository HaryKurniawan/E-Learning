use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    entities::course::{self, Entity as Course},
    handlers::{
        courses::{validate_category, validate_level, validate_progress},
        error::{err_response, ApiResult},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct UpdateCoursePayload {
    pub title: Option<String>,
    pub instructor: Option<String>,
    pub category: Option<String>,
    pub level: Option<String>,
    pub duration: Option<String>,
    pub description: Option<String>,
    pub syllabus: Option<String>,
    pub progress: Option<String>,
}

pub async fn update_course(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateCoursePayload>,
) -> ApiResult<Json<course::Model>> {
    let existing = Course::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| err_response(StatusCode::NOT_FOUND, format!("Course {id} not found")))?;

    let is_editing_metadata = payload.title.is_some()
        || payload.instructor.is_some()
        || payload.category.is_some()
        || payload.level.is_some()
        || payload.duration.is_some()
        || payload.description.is_some()
        || payload.syllabus.is_some();

    let can_edit_course =
        auth_user.is_admin() || (auth_user.is_instructor() && existing.user_id == auth_user.id);

    if is_editing_metadata && !can_edit_course {
        return Err(err_response(
            StatusCode::FORBIDDEN,
            "Anda tidak memiliki izin mengubah detail kelas ini",
        ));
    }

    let mut active: course::ActiveModel = existing.into();

    if let Some(title) = payload.title {
        let trimmed = title.trim().to_string();
        if trimmed.is_empty() {
            return Err(err_response(StatusCode::BAD_REQUEST, "Judul kelas wajib diisi"));
        }
        active.title = Set(trimmed);
    }

    if let Some(instructor) = payload.instructor {
        let trimmed = instructor.trim().to_string();
        if trimmed.is_empty() {
            return Err(err_response(
                StatusCode::BAD_REQUEST,
                "Nama mentor/instruktur wajib diisi",
            ));
        }
        active.instructor = Set(trimmed);
    }

    if let Some(category) = payload.category {
        validate_category(&category)?;
        active.category = Set(category);
    }

    if let Some(level) = payload.level {
        validate_level(&level)?;
        active.level = Set(level);
    }

    if let Some(duration) = payload.duration {
        let trimmed = duration.trim().to_string();
        if !trimmed.is_empty() {
            active.duration = Set(trimmed);
        }
    }

    if let Some(description) = payload.description {
        active.description = Set(description.trim().to_string());
    }

    if let Some(syllabus) = payload.syllabus {
        active.syllabus = Set(syllabus.trim().to_string());
    }

    if let Some(progress) = payload.progress {
        validate_progress(&progress)?;
        active.progress = Set(progress);
    }

    active.updated_at = Set(Utc::now());

    let updated = active
        .update(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(updated))
}
