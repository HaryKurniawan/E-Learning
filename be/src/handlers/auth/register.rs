use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::CookieJar;
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::Deserialize;

use crate::{
    auth::{build_auth_cookie, create_jwt, hash_password},
    entities::user::{self, Entity as User},
    handlers::{
        auth::UserResponse,
        error::{err_response, ApiResult},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct RegisterPayload {
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: Option<String>,
}

pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<RegisterPayload>,
) -> ApiResult<(StatusCode, CookieJar, Json<UserResponse>)> {
    let name = payload.name.trim().to_string();
    let email = payload.email.trim().to_lowercase();

    if name.is_empty() {
        return Err(err_response(StatusCode::BAD_REQUEST, "Nama wajib diisi"));
    }
    if !email.contains('@') || email.len() < 5 {
        return Err(err_response(StatusCode::BAD_REQUEST, "Email tidak valid"));
    }
    if payload.password.len() < 6 {
        return Err(err_response(
            StatusCode::BAD_REQUEST,
            "Password minimal 6 karakter",
        ));
    }

    let role = match payload.role.as_deref() {
        Some("instructor") => "instructor".to_string(),
        _ => "user".to_string(),
    };

    let existing = User::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if existing.is_some() {
        return Err(err_response(StatusCode::CONFLICT, "Email sudah terdaftar"));
    }

    let password_hash = hash_password(&payload.password)
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let new_user = user::ActiveModel {
        name: Set(name),
        email: Set(email),
        role: Set(role),
        password_hash: Set(password_hash),
        created_at: Set(Utc::now()),
        ..Default::default()
    };

    let created = new_user
        .insert(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let token = create_jwt(
        created.id,
        &created.email,
        &created.name,
        &created.role,
        &state.jwt_secret,
    )
    .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let jar = jar.add(build_auth_cookie(token));

    Ok((
        StatusCode::CREATED,
        jar,
        Json(UserResponse {
            id: created.id,
            name: created.name,
            email: created.email,
            role: created.role,
        }),
    ))
}
