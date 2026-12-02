use axum::Json;
use axum_extra::extract::cookie::CookieJar;

use crate::auth::build_logout_cookie;

pub async fn logout(jar: CookieJar) -> (CookieJar, Json<serde_json::Value>) {
    let jar = jar.add(build_logout_cookie());
    (jar, Json(serde_json::json!({ "message": "Berhasil logout" })))
}
