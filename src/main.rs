use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

mod controllers;
mod models;
mod services;
mod dto;
mod routes;

use models::user_model::UserModel;
use routes::init_routes;

#[tokio::main]
async fn main() {
    // Инициализируем CORS
    let cors = CorsLayer::permissive();
    
    // Создаём UserModel с тестовыми данными
    let user_model = Arc::new(UserModel::new());
    
    // Инициализируем все маршруты
    let app = init_routes(user_model)
        .layer(cors);

    // Настраиваем адрес и слушатель
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    
    println!("🚀 Server listening on http://0.0.0.0:3000");
    println!("📚 API endpoints:");
    println!("");
    println!("  ============ USERS =============");
    println!("   POST   /api/users/login");
    println!("   POST   /api/users/register");
    println!("   GET    /api/users");
    println!("   GET    /api/users/:id");
    println!("   PUT    /api/users/:id");
    println!("   DELETE /api/users/:id");
    println!("");
    println!("  ============ ROOMS =============");
    println!("   GET    /api/rooms");
    println!("   GET    /api/rooms/:id");
    println!("   GET    /api/rooms/:id/availability?check_in=2026-04-15&check_out=2026-04-20");
    println!("");
    println!("  ============ BOOKINGS ===========");
    println!("   GET    /api/bookings");
    println!("   GET    /api/bookings?user_id=1");
    println!("   GET    /api/bookings/:id");
    println!("   POST   /api/bookings");
    println!("   PUT    /api/bookings/:id/cancel");
    println!("   DELETE /api/bookings/:id");
    println!("");

    axum::serve(listener, app).await.unwrap();
}
