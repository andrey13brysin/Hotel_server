use axum::{
    extract::{State, Path},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;
use crate::dto::{ErrorResponse, CreateRoomRequest, UpdateRoomRequest};
use crate::routes::AppState;

/// Получить все комнаты
pub async fn get_all_rooms(State(state): State<AppState>) -> impl IntoResponse {
    let rooms = state.room_service.get_all_rooms().await;
    (StatusCode::OK, Json(rooms)).into_response()
}

/// Получить комнату по ID
pub async fn get_room(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.room_service.get_room_by_id(id).await {
        Some(room) => (StatusCode::OK, Json(room)).into_response(),
        None => (StatusCode::NOT_FOUND, Json(ErrorResponse { error: "Номер не найден".to_string() })).into_response(),
    }
}

/// Создать новый номер
pub async fn create_room(
    State(state): State<AppState>,
    Json(req): Json<CreateRoomRequest>,
) -> impl IntoResponse {
    match state.room_service.create_room(req).await {
        Ok(room) => (StatusCode::CREATED, Json(room)).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, Json(ErrorResponse { error })).into_response(),
    }
}

/// Обновить номер
pub async fn update_room(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateRoomRequest>,
) -> impl IntoResponse {
    match state.room_service.update_room(id, req).await {
        Ok(room) => (StatusCode::OK, Json(room)).into_response(),
        Err(error) => (StatusCode::NOT_FOUND, Json(ErrorResponse { error })).into_response(),
    }
}

/// Удалить номер
pub async fn delete_room(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.room_service.delete_room(id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"status": "deleted", "id": id}))).into_response(),
        Err(error) => (StatusCode::NOT_FOUND, Json(ErrorResponse { error })).into_response(),
    }
}
