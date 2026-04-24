use crate::dto::{Booking, CreateBookingRequest, UpdateBookingRequest, AvailabilityResponse};
use chrono::NaiveDate;
use sqlx::PgPool;

/// Service слой для бронирований — работает с PostgreSQL
#[derive(Clone)]
pub struct BookingService {
    pool: PgPool,
}

impl BookingService {
    pub fn new(pool: PgPool) -> Self {
        BookingService { pool }
    }

    /// Получить все брони или брони конкретного пользователя
    pub async fn get_bookings(&self, user_id: Option<i64>) -> Vec<Booking> {
        match user_id {
            Some(uid) => sqlx::query_as::<_, Booking>(
                "SELECT id, user_id, room_id, check_in, check_out, status, total_price, created_at
                 FROM bookings WHERE user_id = $1 ORDER BY id",
            )
            .bind(uid)
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default(),

            None => sqlx::query_as::<_, Booking>(
                "SELECT id, user_id, room_id, check_in, check_out, status, total_price, created_at
                 FROM bookings ORDER BY id",
            )
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default(),
        }
    }

    /// Получить бронь по ID
    pub async fn get_booking_by_id(&self, id: i64) -> Option<Booking> {
        sqlx::query_as::<_, Booking>(
            "SELECT id, user_id, room_id, check_in, check_out, status, total_price, created_at
             FROM bookings WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .unwrap_or(None)
    }

    /// Создать новое бронирование
    pub async fn create_booking(
        &self,
        req: CreateBookingRequest,
        price_per_night: i64,
    ) -> Result<Booking, String> {
        let check_in = NaiveDate::parse_from_str(&req.check_in, "%Y-%m-%d")
            .map_err(|_| "Неверный формат даты check_in (ожидается YYYY-MM-DD)".to_string())?;
        let check_out = NaiveDate::parse_from_str(&req.check_out, "%Y-%m-%d")
            .map_err(|_| "Неверный формат даты check_out (ожидается YYYY-MM-DD)".to_string())?;

        let nights = (check_out - check_in).num_days();
        if nights <= 0 {
            return Err("check_out должен быть позже check_in".to_string());
        }

        let total_price = price_per_night * nights;

        sqlx::query_as::<_, Booking>(
            "INSERT INTO bookings (user_id, room_id, check_in, check_out, status, total_price, created_at)
             VALUES ($1, $2, $3, $4, 'pending', $5, to_char(current_date, 'YYYY-MM-DD'))
             RETURNING id, user_id, room_id, check_in, check_out, status, total_price, created_at",
        )
        .bind(req.user_id)
        .bind(req.room_id)
        .bind(&req.check_in)
        .bind(&req.check_out)
        .bind(total_price)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| e.to_string())
    }

    /// Обновить бронирование (даты + статус)
    pub async fn update_booking(
        &self,
        id: i64,
        req: UpdateBookingRequest,
    ) -> Result<Booking, String> {
        if req.check_in >= req.check_out {
            return Err("check_out должен быть позже check_in".to_string());
        }

        sqlx::query_as::<_, Booking>(
            "UPDATE bookings SET check_in = $1, check_out = $2, status = $3
             WHERE id = $4
             RETURNING id, user_id, room_id, check_in, check_out, status, total_price, created_at",
        )
        .bind(&req.check_in)
        .bind(&req.check_out)
        .bind(&req.status)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Бронирование не найдено".to_string())
    }

    /// Отменить бронирование
    pub async fn cancel_booking(&self, id: i64) -> Result<(), String> {
        let res = sqlx::query("UPDATE bookings SET status = 'cancelled' WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;

        if res.rows_affected() == 0 {
            Err("Бронирование не найдено".to_string())
        } else {
            Ok(())
        }
    }

    /// Удалить бронирование
    pub async fn delete_booking(&self, id: i64) -> Result<(), String> {
        let res = sqlx::query("DELETE FROM bookings WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;

        if res.rows_affected() == 0 {
            Err("Бронирование не найдено".to_string())
        } else {
            Ok(())
        }
    }

    /// Проверить доступность комнаты на даты
    pub async fn check_availability(
        &self,
        room_id: i64,
        check_in: String,
        check_out: String,
    ) -> AvailabilityResponse {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bookings
             WHERE room_id = $1
               AND status != 'cancelled'
               AND check_in  < $3
               AND check_out > $2",
        )
        .bind(room_id)
        .bind(&check_in)
        .bind(&check_out)
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0);

        AvailabilityResponse {
            available: count == 0,
            room_id,
            check_in,
            check_out,
        }
    }
}
