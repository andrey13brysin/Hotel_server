use axum::{
    Router,
    routing::{get, post, put, delete},
};
use std::sync::Arc;
use crate::controllers::{user_controller, room_controller, booking_controller};
use crate::services::{user_service::UserService, room_service::RoomService, booking_service::BookingService};
use crate::models::user_model::UserModel;

/// Общее состояние приложения (AppState)
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
    pub room_service: RoomService,
    pub booking_service: BookingService,
}

/// Инициализировать все маршруты
pub fn init_routes(user_model: Arc<UserModel>) -> Router {
    let user_service = Arc::new(UserService::new(user_model));
    let room_service = RoomService::new();
    let booking_service = BookingService::new();

    let app_state = AppState {
        user_service,
        room_service,
        booking_service,
    };

    Router::new()
        // ============ USERS ROUTES ============
        .route("/api/users/login", post(user_controller::login))
        .route("/api/users/register", post(user_controller::register))
        .route("/api/users", get(user_controller::get_all_users))
        .route("/api/users/:id", get(user_controller::get_user))
        .route("/api/users/:id", put(user_controller::update_user))
        .route("/api/users/:id", delete(user_controller::delete_user))
        
        // ============ ROOMS ROUTES ============
        .route("/api/rooms", get(room_controller::get_all_rooms))
        .route("/api/rooms", post(room_controller::create_room))
        .route("/api/rooms/:id", get(room_controller::get_room))
        .route("/api/rooms/:id", put(room_controller::update_room))
        .route("/api/rooms/:id", delete(room_controller::delete_room))
        .route("/api/rooms/:id/availability", get(booking_controller::check_availability))

        // ============ BOOKINGS ROUTES ============
        // ⚠️ ВАЖНО: Более специфичные маршруты должны идти РАНЬШЕ
        .route("/api/bookings/:id/cancel", put(booking_controller::cancel_booking))

        .route("/api/bookings", get(booking_controller::get_bookings))
        .route("/api/bookings", post(booking_controller::create_booking))
        .route("/api/bookings/:id", get(booking_controller::get_booking))
        .route("/api/bookings/:id", put(booking_controller::update_booking))
        .route("/api/bookings/:id", delete(booking_controller::delete_booking))
        
        .with_state(app_state)
}


