use serde::{Deserialize, Serialize};

/// Ответ после логина
#[derive(Serialize, Deserialize)]
pub struct LoginResponse {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub role: String,
    pub phone: Option<String>,
    pub passport_data: Option<String>,
    pub message: String,
}

/// Ответ ошибки
#[derive(Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
}