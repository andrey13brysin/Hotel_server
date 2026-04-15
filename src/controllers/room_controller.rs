use axum::{
    extract::{State, Path},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::dto::ErrorResponse;
use crate::routes::AppState;

/// Получить все комнаты
pub async fn get_all_rooms(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rooms = state.room_service.get_all_rooms();
    (StatusCode::OK, Json(rooms)).into_response()
}

/// Получить комнату по ID
pub async fn get_room(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.room_service.get_room_by_id(id) {
        Some(room) => (StatusCode::OK, Json(room)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse { error: "Room not found".to_string() }),
        ).into_response(),
    }
}

