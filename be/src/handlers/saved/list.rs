use axum::{extract::State, http::StatusCode, Json};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::Serialize;
use std::collections::HashSet;

use crate::{
    auth::AuthUser,
    entities::{
        article::Entity as Article,
        course::{self, Entity as Course},
        saved_item::{self, Entity as SavedItem},
    },
    handlers::{
        articles::list::ArticleWithSaved,
        error::{err_response, ApiResult},
    },
    state::AppState,
};

#[derive(Debug, Serialize)]
pub struct SavedResponse {
    pub articles: Vec<ArticleWithSaved>,
    pub courses: Vec<course::Model>,
}

pub async fn list_saved(
    auth_user: AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<SavedResponse>> {
    let saved_items = SavedItem::find()
        .filter(saved_item::Column::UserId.eq(auth_user.id))
        .all(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let article_ids: HashSet<i32> = saved_items
        .iter()
        .filter(|s| s.item_type == "article")
        .map(|s| s.item_id)
        .collect();

    let course_ids: HashSet<i32> = saved_items
        .iter()
        .filter(|s| s.item_type == "course")
        .map(|s| s.item_id)
        .collect();

    let articles = if article_ids.is_empty() {
        vec![]
    } else {
        Article::find()
            .all(&state.db)
            .await
            .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .into_iter()
            .filter(|a| article_ids.contains(&a.id))
            .map(|a| ArticleWithSaved {
                id: a.id,
                user_id: a.user_id,
                title: a.title,
                author: a.author,
                category: a.category,
                read_time: a.read_time,
                content: a.content,
                created_at: a.created_at.to_rfc3339(),
                is_saved: true,
            })
            .collect()
    };

    let courses = if course_ids.is_empty() {
        vec![]
    } else {
        Course::find()
            .all(&state.db)
            .await
            .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .into_iter()
            .filter(|c| course_ids.contains(&c.id))
            .collect()
    };

    Ok(Json(SavedResponse { articles, courses }))
}
