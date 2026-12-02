pub mod login;
pub mod logout;
pub mod me;
pub mod register;

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub role: String,
}
