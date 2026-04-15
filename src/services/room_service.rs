use crate::dto::{Room, CreateRoomRequest, UpdateRoomRequest};
use sqlx::PgPool;

/// Service слой для номеров — работает с PostgreSQL
#[derive(Clone)]
pub struct RoomService {
    pool: PgPool,
}

impl RoomService {
    pub fn new(pool: PgPool) -> Self {
        RoomService { pool }
    }

    pub async fn get_all_rooms(&self) -> Vec<Room> {
        sqlx::query_as::<_, Room>(
            "SELECT id, title, description, price_per_night, capacity FROM rooms ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default()
    }

    pub async fn get_room_by_id(&self, id: i64) -> Option<Room> {
        sqlx::query_as::<_, Room>(
            "SELECT id, title, description, price_per_night, capacity FROM rooms WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .unwrap_or(None)
    }

    pub async fn create_room(&self, req: CreateRoomRequest) -> Result<Room, String> {
        sqlx::query_as::<_, Room>(
            "INSERT INTO rooms (title, description, price_per_night, capacity)
             VALUES ($1, $2, $3, $4)
             RETURNING id, title, description, price_per_night, capacity",
        )
        .bind(&req.title)
        .bind(&req.description)
        .bind(req.price_per_night)
        .bind(req.capacity)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| e.to_string())
    }

    pub async fn update_room(&self, id: i64, req: UpdateRoomRequest) -> Result<Room, String> {
        sqlx::query_as::<_, Room>(
            "UPDATE rooms
             SET title = $1, description = $2, price_per_night = $3, capacity = $4
             WHERE id = $5
             RETURNING id, title, description, price_per_night, capacity",
        )
        .bind(&req.title)
        .bind(&req.description)
        .bind(req.price_per_night)
        .bind(req.capacity)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Номер не найден".to_string())
    }

    pub async fn delete_room(&self, id: i64) -> Result<(), String> {
        let res = sqlx::query("DELETE FROM rooms WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;

        if res.rows_affected() == 0 {
            Err("Номер не найден".to_string())
        } else {
            Ok(())
        }
    }
}
