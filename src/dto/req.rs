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
    pub phone: Option<String>,
    pub passport_data: Option<String>,
}

/// Запрос для создания бронирования
#[derive(Serialize, Deserialize)]
pub struct CreateBookingRequest {
    pub user_id: i64,
    pub room_id: i64,
    pub check_in: String,
    pub check_out: String,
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
    pub price_per_night: i64,
    pub capacity: i64,
}

/// Запрос для обновления номера
#[derive(Serialize, Deserialize)]
pub struct UpdateRoomRequest {
    pub title: String,
    pub description: String,
    pub price_per_night: i64,
    pub capacity: i64,
}
