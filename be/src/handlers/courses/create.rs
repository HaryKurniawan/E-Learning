use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, Set};
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    entities::course,
    handlers::{
        courses::{validate_category, validate_level, validate_progress},
        error::{err_response, ApiResult},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateCoursePayload {
    pub title: String,
    pub instructor: String,
    pub category: Option<String>,
    pub level: Option<String>,
    pub duration: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub syllabus: String,
    pub progress: Option<String>,
}

pub async fn create_course(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateCoursePayload>,
) -> ApiResult<(StatusCode, Json<course::Model>)> {
    if !auth_user.can_manage_courses() {
        return Err(err_response(
            StatusCode::FORBIDDEN,
            "Hanya Admin atau Pemateri yang dapat membuat kelas",
        ));
    }

    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(err_response(StatusCode::BAD_REQUEST, "Judul kelas wajib diisi"));
    }

    let instructor = payload.instructor.trim().to_string();
    if instructor.is_empty() {
        return Err(err_response(
            StatusCode::BAD_REQUEST,
            "Nama mentor/instruktur wajib diisi",
        ));
    }

    let category = payload.category.unwrap_or_else(|| "Design".to_string());
    validate_category(&category)?;

    let level = payload.level.unwrap_or_else(|| "Beginner".to_string());
    validate_level(&level)?;

    let progress = payload.progress.unwrap_or_else(|| "not_started".to_string());
    validate_progress(&progress)?;

    let duration = payload
        .duration
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| "4h 30m".to_string());

    let now = Utc::now();
    let active_model = course::ActiveModel {
        user_id: Set(auth_user.id),
        title: Set(title),
        instructor: Set(instructor),
        category: Set(category),
        level: Set(level),
        duration: Set(duration),
        description: Set(payload.description.trim().to_string()),
        syllabus: Set(payload.syllabus.trim().to_string()),
        progress: Set(progress),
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
