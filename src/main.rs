use std::net::SocketAddr;
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::CorsLayer;

mod controllers;
mod models;
mod services;
mod dto;
mod routes;

use routes::init_routes;

#[tokio::main]
async fn main() {
    // Загружаем переменные окружения из .env
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL не задан. Создайте файл .env с DATABASE_URL=postgres://...");

    // Подключаемся к PostgreSQL (пул до 5 соединений)
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Не удалось подключиться к PostgreSQL. Проверьте DATABASE_URL и что сервер запущен.");

    // Автоматически применяем миграции из папки ./migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Ошибка применения миграций");

    println!("✅ База данных подключена, миграции применены");

    let cors = CorsLayer::permissive();
    let app  = init_routes(pool).layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    println!("🚀 Сервер запущен: http://0.0.0.0:3000");
    println!();
    println!("  ── USERS ──────────────────────────────────");
    println!("   POST   /api/users/login");
    println!("   POST   /api/users/register");
    println!("   GET    /api/users");
    println!("   GET    /api/users/:id");
    println!("   PUT    /api/users/:id");
    println!("   DELETE /api/users/:id");
    println!();
    println!("  ── ROOMS ──────────────────────────────────");
    println!("   GET    /api/rooms");
    println!("   POST   /api/rooms");
    println!("   GET    /api/rooms/:id");
    println!("   PUT    /api/rooms/:id");
    println!("   DELETE /api/rooms/:id");
    println!("   GET    /api/rooms/:id/availability?check_in=YYYY-MM-DD&check_out=YYYY-MM-DD");
    println!();
    println!("  ── BOOKINGS ───────────────────────────────");
    println!("   GET    /api/bookings");
    println!("   GET    /api/bookings?user_id=1");
    println!("   POST   /api/bookings");
    println!("   GET    /api/bookings/:id");
    println!("   PUT    /api/bookings/:id");
    println!("   PUT    /api/bookings/:id/cancel");
    println!("   DELETE /api/bookings/:id");

    axum::serve(listener, app).await.unwrap();
}
