use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    entities::saved_item::{self, Entity as SavedItem},
    handlers::error::{err_response, ApiResult},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct ToggleSavedPayload {
    pub item_type: String,
    pub item_id: i32,
}

#[derive(Debug, Serialize)]
pub struct ToggleSavedResponse {
    pub saved: bool,
}

pub async fn toggle_saved(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<ToggleSavedPayload>,
) -> ApiResult<Json<ToggleSavedResponse>> {
    if payload.item_type != "article" && payload.item_type != "course" {
        return Err(err_response(
            StatusCode::BAD_REQUEST,
            "item_type harus 'article' atau 'course'",
        ));
    }

    let existing = SavedItem::find()
        .filter(saved_item::Column::UserId.eq(auth_user.id))
        .filter(saved_item::Column::ItemType.eq(&payload.item_type))
        .filter(saved_item::Column::ItemId.eq(payload.item_id))
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if let Some(record) = existing {
        SavedItem::delete_by_id(record.id)
            .exec(&state.db)
            .await
            .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        return Ok(Json(ToggleSavedResponse { saved: false }));
    }

    let new_item = saved_item::ActiveModel {
        user_id: Set(auth_user.id),
        item_type: Set(payload.item_type),
        item_id: Set(payload.item_id),
        created_at: Set(Utc::now()),
        ..Default::default()
    };

    new_item
        .insert(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(ToggleSavedResponse { saved: true }))
}
