use serde::{Deserialize, Serialize};

/// Запрос для логина
#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Запрос для регистрации
#[derive(Serialize, Deserialize)]
pub struct RegisterRequest {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String,
}

/// Запрос для обновления профиля
#[derive(Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
}

/// Запрос для создания бронирования
#[derive(Serialize, Deserialize)]
pub struct CreateBookingRequest {
    pub user_id: i64,
    pub room_id: i64,
    pub check_in: String,  // "2026-04-15"
    pub check_out: String, // "2026-04-20"
}

/// Запрос для обновления бронирования
#[derive(Serialize, Deserialize)]
pub struct UpdateBookingRequest {
    pub check_in: String,
    pub check_out: String,
    pub status: String,
}

/// Запрос для создания номера
#[derive(Serialize, Deserialize)]
pub struct CreateRoomRequest {
    pub title: String,
    pub description: String,
    pub price_per_night: u32,
    pub capacity: u32,
}

/// Запрос для обновления номера
#[derive(Serialize, Deserialize)]
pub struct UpdateRoomRequest {
    pub title: String,
    pub description: String,
    pub price_per_night: u32,
    pub capacity: u32,
}