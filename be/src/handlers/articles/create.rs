use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, Set};
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    entities::article,
    handlers::{
        articles::list::ArticleWithSaved,
        error::{err_response, ApiResult},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateArticlePayload {
    pub title: String,
    pub category: Option<String>,
    pub read_time: Option<String>,
    pub content: String,
}

pub async fn create_article(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateArticlePayload>,
) -> ApiResult<(StatusCode, Json<ArticleWithSaved>)> {
    if !auth_user.can_manage_courses() {
        return Err(err_response(
            StatusCode::FORBIDDEN,
            "Hanya Admin atau Pemateri yang dapat membuat artikel",
        ));
    }

    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(err_response(StatusCode::BAD_REQUEST, "Judul artikel wajib diisi"));
    }

    let content = payload.content.trim().to_string();
    if content.is_empty() {
        return Err(err_response(StatusCode::BAD_REQUEST, "Konten artikel wajib diisi"));
    }

    let category = payload
        .category
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "Design".to_string());

    let read_time = payload
        .read_time
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| "4 min read".to_string());

    let model = article::ActiveModel {
        user_id: Set(auth_user.id),
        title: Set(title),
        author: Set(auth_user.name),
        category: Set(category),
        read_time: Set(read_time),
        content: Set(content),
        created_at: Set(Utc::now()),
        ..Default::default()
    };

    let created = model
        .insert(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(ArticleWithSaved {
            id: created.id,
            user_id: created.user_id,
            title: created.title,
            author: created.author,
            category: created.category,
            read_time: created.read_time,
            content: created.content,
            created_at: created.created_at.to_rfc3339(),
            is_saved: false,
        }),
    ))
}
