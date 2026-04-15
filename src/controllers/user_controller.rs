use axum::{
    extract::{State, Path},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;
use crate::dto::{LoginRequest, RegisterRequest, UpdateUserRequest, ErrorResponse};
use crate::routes::AppState;

/// Логин пользователя
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    match state.user_service.login(req) {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(error) => (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}

/// Регистрация нового пользователя
pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> impl IntoResponse {
    match state.user_service.register(req.first_name, req.last_name, req.email, req.password) {
        Ok(user) => (StatusCode::CREATED, Json(user)).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}

/// Получить профиль пользователя по ID
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.user_service.get_user_by_id(id) {
        Some(user) => (StatusCode::OK, Json(user)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse { error: "User not found".to_string() }),
        ).into_response(),
    }
}

/// Получить всех пользователей (для отладки)
pub async fn get_all_users(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let users = state.user_service.get_all_users();
    (StatusCode::OK, Json(users)).into_response()
}

/// Обновить профиль пользователя
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateUserRequest>,
) -> impl IntoResponse {
    match state.user_service.update_user(id, req.first_name, req.last_name, req.email) {
        Ok(user) => (StatusCode::OK, Json(user)).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}

/// Удалить пользователя
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.user_service.delete_user(id) {
        Ok(_) => (StatusCode::OK, Json(json!({"status": "deleted", "id": id}))).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error }),
        ).into_response(),
    }
}
