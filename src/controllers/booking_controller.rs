use axum::{
    extract::{State, Path, Query},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use crate::dto::{CreateBookingRequest, UpdateBookingRequest, ErrorResponse};
use crate::routes::AppState;

#[derive(Deserialize)]
pub struct UserIdQuery {
    pub user_id: Option<i64>,
}

#[derive(Deserialize)]
pub struct AvailabilityQuery {
    pub check_in: String,
    pub check_out: String,
}

/// Получить все брони или брони пользователя
pub async fn get_bookings(
    State(state): State<AppState>,
    Query(params): Query<UserIdQuery>,
) -> impl IntoResponse {
    let bookings = state.booking_service.get_bookings(params.user_id);
    (StatusCode::OK, Json(bookings)).into_response()
}

/// Получить одно бронирование по ID
pub async fn get_booking(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.booking_service.get_booking_by_id(id) {
        Some(booking) => (StatusCode::OK, Json(booking)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse { error: "Бронирование не найдено".to_string() }),
        ).into_response(),
    }
}

/// Создать новое бронирование
pub async fn create_booking(
    State(state): State<AppState>,
    Json(req): Json<CreateBookingRequest>,
) -> impl IntoResponse {
    // Проверяем что комната существует
    let room = match state.room_service.get_room_by_id(req.room_id) {
        Some(r) => r,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse { error: "Комната не найдена".to_string() }),
            ).into_response()
        }
    };

    // Проверяем доступность
    let availability = state.booking_service.check_availability(
        req.room_id,
        req.check_in.clone(),
        req.check_out.clone(),
    );

    if !availability.available {
        return (
            StatusCode::CONFLICT,
            Json(ErrorResponse { error: "Комната недоступна на выбранные даты".to_string() }),
        ).into_response();
    }

    // Создаём бронирование
    match state.booking_service.create_booking(req, room.price_per_night) {
        Ok(booking) => (StatusCode::CREATED, Json(booking)).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}

/// Обновить бронирование
pub async fn update_booking(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateBookingRequest>,
) -> impl IntoResponse {
    match state.booking_service.update_booking(id, req) {
        Ok(booking) => (StatusCode::OK, Json(booking)).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}

/// Отменить бронирование
pub async fn cancel_booking(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.booking_service.cancel_booking(id) {
        Ok(_) => (StatusCode::OK, Json(json!({"status": "cancelled", "id": id}))).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}

/// Удалить бронирование
pub async fn delete_booking(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.booking_service.delete_booking(id) {
        Ok(_) => (StatusCode::OK, Json(json!({"status": "deleted", "id": id}))).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}

/// Проверить доступность комнаты
pub async fn check_availability(
    State(state): State<AppState>,
    Path(room_id): Path<i64>,
    Query(params): Query<AvailabilityQuery>,
) -> impl IntoResponse {
    let result = state.booking_service.check_availability(room_id, params.check_in, params.check_out);
    (StatusCode::OK, Json(result)).into_response()
}
