pub mod req;
pub mod res;

use serde::{Deserialize, Serialize};

pub use req::{LoginRequest, RegisterRequest, UpdateUserRequest, CreateBookingRequest,
              UpdateBookingRequest, CreateRoomRequest, UpdateRoomRequest};
pub use res::{LoginResponse, ErrorResponse};

/// Пользователь
#[derive(Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    #[serde(default = "default_role")]
    pub role: String,
    pub phone: Option<String>,
    pub passport_data: Option<String>,
}

fn default_role() -> String {
    "user".to_string()
}

/// Номер гостиницы
#[derive(Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Room {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub price_per_night: i64,
    pub capacity: i64,
}

/// Бронирование
#[derive(Serialize, Deserialize, Clone, Debug, sqlx::FromRow)]
pub struct Booking {
    pub id: i64,
    pub user_id: i64,
    pub room_id: i64,
    pub check_in: String,
    pub check_out: String,
    pub status: String,
    pub total_price: i64,
    pub created_at: String,
}

/// Ответ о доступности комнаты
#[derive(Serialize, Deserialize)]
pub struct AvailabilityResponse {
    pub available: bool,
    pub room_id: i64,
    pub check_in: String,
    pub check_out: String,
}
