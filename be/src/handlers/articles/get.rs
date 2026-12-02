use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{
    auth::AuthUser,
    entities::{
        article::Entity as Article,
        saved_item::{self, Entity as SavedItem},
    },
    handlers::{
        articles::list::ArticleWithSaved,
        error::{err_response, ApiResult},
    },
    state::AppState,
};

pub async fn get_article(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> ApiResult<Json<ArticleWithSaved>> {
    let a = Article::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| err_response(StatusCode::NOT_FOUND, format!("Article {id} not found")))?;

    let is_saved = SavedItem::find()
        .filter(saved_item::Column::UserId.eq(auth_user.id))
        .filter(saved_item::Column::ItemType.eq("article"))
        .filter(saved_item::Column::ItemId.eq(a.id))
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .is_some();

    Ok(Json(ArticleWithSaved {
        id: a.id,
        user_id: a.user_id,
        title: a.title,
        author: a.author,
        category: a.category,
        read_time: a.read_time,
        content: a.content,
        created_at: a.created_at.to_rfc3339(),
        is_saved,
    }))
}
