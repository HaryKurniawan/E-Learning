use axum::Json;

use crate::{auth::AuthUser, handlers::auth::UserResponse};

pub async fn me(auth_user: AuthUser) -> Json<UserResponse> {
    Json(UserResponse {
        id: auth_user.id,
        name: auth_user.name,
        email: auth_user.email,
        role: auth_user.role,
    })
}
