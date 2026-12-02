use axum::{extract::State, http::StatusCode, Json};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde::Serialize;
use std::collections::HashSet;

use crate::{
    auth::AuthUser,
    entities::{
        article::Entity as Article,
        saved_item::{self, Entity as SavedItem},
    },
    handlers::error::{err_response, ApiResult},
    state::AppState,
};

#[derive(Debug, Serialize)]
pub struct ArticleWithSaved {
    pub id: i32,
    pub user_id: i32,
    pub title: String,
    pub author: String,
    pub category: String,
    pub read_time: String,
    pub content: String,
    pub created_at: String,
    pub is_saved: bool,
}

pub async fn list_articles(
    auth_user: AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<ArticleWithSaved>>> {
    let articles = Article::find()
        .order_by_desc(crate::entities::article::Column::Id)
        .all(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let saved = SavedItem::find()
        .filter(saved_item::Column::UserId.eq(auth_user.id))
        .filter(saved_item::Column::ItemType.eq("article"))
        .all(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let saved_ids: HashSet<i32> = saved.into_iter().map(|s| s.item_id).collect();

    let result = articles
        .into_iter()
        .map(|a| ArticleWithSaved {
            id: a.id,
            user_id: a.user_id,
            title: a.title,
            author: a.author,
            category: a.category,
            read_time: a.read_time,
            content: a.content,
            created_at: a.created_at.to_rfc3339(),
            is_saved: saved_ids.contains(&a.id),
        })
        .collect();

    Ok(Json(result))
}
