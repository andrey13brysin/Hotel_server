use crate::dto::{Booking, CreateBookingRequest, UpdateBookingRequest, AvailabilityResponse};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

/// Service слой для работы с бронированиями
#[derive(Clone)]
pub struct BookingService {
    bookings: Arc<Mutex<HashMap<i64, Booking>>>,
    last_id: Arc<Mutex<i64>>,
}

impl BookingService {
    pub fn new() -> Self {
        let mut bookings = HashMap::new();
        
        // Добавляем тестовые брони
        bookings.insert(1, Booking {
            id: 1,
            user_id: 1,
            room_id: 1,
            check_in: "2026-04-15".to_string(),
            check_out: "2026-04-20".to_string(),
            status: "confirmed".to_string(),
            total_price: 750,
            created_at: "2026-04-11".to_string(),
        });

        BookingService {
            bookings: Arc::new(Mutex::new(bookings)),
            last_id: Arc::new(Mutex::new(1)),
        }
    }

    /// Получить все брони пользователя или все брони
    pub fn get_bookings(&self, user_id: Option<i64>) -> Vec<Booking> {
        let bookings = self.bookings.lock().unwrap();
        
        if let Some(uid) = user_id {
            bookings.values()
                .filter(|b| b.user_id == uid)
                .cloned()
                .collect()
        } else {
            bookings.values().cloned().collect()
        }
    }

    /// Получить бронь по ID
    pub fn get_booking_by_id(&self, id: i64) -> Option<Booking> {
        let bookings = self.bookings.lock().unwrap();
        bookings.get(&id).cloned()
    }

    /// Создать новое бронирование
    pub fn create_booking(&self, req: CreateBookingRequest, price_per_night: u32) -> Result<Booking, String> {
        // Проверяем что даты правильные (простая проверка)
        if req.check_in >= req.check_out {
            return Err("check_out должен быть позже check_in".to_string());
        }

        // Считаем количество ночей (упрощённо - количество дней)
        let nights: u32 = 1; // В реальном приложении нужно парсить даты
        let total_price = price_per_night * nights;

        let mut last_id = self.last_id.lock().unwrap();
        *last_id += 1;
        let id = *last_id;

        let booking = Booking {
            id,
            user_id: req.user_id,
            room_id: req.room_id,
            check_in: req.check_in,
            check_out: req.check_out,
            status: "pending".to_string(),
            total_price,
            created_at: "2026-04-11".to_string(),
        };

        let mut bookings = self.bookings.lock().unwrap();
        bookings.insert(id, booking.clone());

        Ok(booking)
    }

    /// Обновить бронирование
    pub fn update_booking(&self, id: i64, req: UpdateBookingRequest) -> Result<Booking, String> {
        if req.check_in >= req.check_out {
            return Err("check_out должен быть позже check_in".to_string());
        }
        let mut bookings = self.bookings.lock().unwrap();
        if let Some(booking) = bookings.get_mut(&id) {
            booking.check_in = req.check_in;
            booking.check_out = req.check_out;
            booking.status = req.status;
            Ok(booking.clone())
        } else {
            Err("Бронирование не найдено".to_string())
        }
    }

    /// Отменить бронирование
    pub fn cancel_booking(&self, id: i64) -> Result<(), String> {
        let mut bookings = self.bookings.lock().unwrap();
        
        if let Some(booking) = bookings.get_mut(&id) {
            booking.status = "cancelled".to_string();
            Ok(())
        } else {
            Err("Бронирование не найдено".to_string())
        }
    }

    /// Удалить бронирование
    pub fn delete_booking(&self, id: i64) -> Result<(), String> {
        let mut bookings = self.bookings.lock().unwrap();
        if bookings.remove(&id).is_some() {
            Ok(())
        } else {
            Err("Бронирование не найдено".to_string())
        }
    }

    /// Проверить доступность комнаты на даты
    pub fn check_availability(&self, room_id: i64, check_in: String, check_out: String) -> AvailabilityResponse {
        let bookings = self.bookings.lock().unwrap();
        
        // Проверяем нет ли пересечений с существующими бронями
        let is_available = !bookings.values().any(|b| {
            b.room_id == room_id 
            && b.status != "cancelled"
            && !(check_out <= b.check_in || check_in >= b.check_out)
        });

        AvailabilityResponse {
            available: is_available,
            room_id,
            check_in,
            check_out,
        }
    }
}
