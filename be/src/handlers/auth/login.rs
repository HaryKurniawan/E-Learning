use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::CookieJar;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::Deserialize;

use crate::{
    auth::{build_auth_cookie, create_jwt, verify_password},
    entities::user::{self, Entity as User},
    handlers::{
        auth::UserResponse,
        error::{err_response, ApiResult},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<LoginPayload>,
) -> ApiResult<(CookieJar, Json<UserResponse>)> {
    let email = payload.email.trim().to_lowercase();

    let user = User::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| err_response(StatusCode::UNAUTHORIZED, "Email atau password salah"))?;

    if !verify_password(&payload.password, &user.password_hash) {
        return Err(err_response(
            StatusCode::UNAUTHORIZED,
            "Email atau password salah",
        ));
    }

    let token = create_jwt(
        user.id,
        &user.email,
        &user.name,
        &user.role,
        &state.jwt_secret,
    )
    .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let jar = jar.add(build_auth_cookie(token));

    Ok((
        jar,
        Json(UserResponse {
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
        }),
    ))
}
