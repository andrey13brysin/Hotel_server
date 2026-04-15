pub mod req;
pub mod res;

use serde::{Deserialize, Serialize};

// Переэкспортируем структуры для упрощения импортов
pub use req::{LoginRequest, RegisterRequest, UpdateUserRequest, CreateBookingRequest, UpdateBookingRequest, CreateRoomRequest, UpdateRoomRequest};
pub use res::{LoginResponse, ErrorResponse};

/// Model структуры для БД - User
#[derive(Serialize, Deserialize, Clone)]
pub struct User {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String,
    #[serde(default = "default_role")]
    pub role: String,  // "user" или "admin"
}

fn default_role() -> String {
    "user".to_string()
}

/// Model структуры для БД - Room
#[derive(Serialize, Deserialize, Clone)]
pub struct Room {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub price_per_night: u32,
    pub capacity: u32,
}

/// Model структуры для БД - Booking (Бронирование)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Booking {
    pub id: i64,
    pub user_id: i64,
    pub room_id: i64,
    pub check_in: String,  // "2026-04-15"
    pub check_out: String, // "2026-04-20"
    pub status: String,    // "pending", "confirmed", "cancelled"
    pub total_price: u32,
    pub created_at: String,
}

/// Запрос на проверку доступности комнаты
#[derive(Serialize, Deserialize)]
pub struct AvailabilityRequest {
    pub check_in: String,
    pub check_out: String,
}

/// Ответ о доступности
#[derive(Serialize, Deserialize)]
pub struct AvailabilityResponse {
    pub available: bool,
    pub room_id: i64,
    pub check_in: String,
    pub check_out: String,
}