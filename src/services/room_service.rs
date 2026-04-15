use crate::dto::{Room, CreateRoomRequest, UpdateRoomRequest};
use std::sync::{Arc, Mutex};

/// Service слой для работы с комнатами
#[derive(Clone)]
pub struct RoomService {
    rooms: Arc<Mutex<Vec<Room>>>,
    last_id: Arc<Mutex<i64>>,
}

impl RoomService {
    pub fn new() -> Self {
        let rooms = vec![
            Room {
                id: 1,
                title: "Люкс".to_string(),
                description: "Номер люкс с видом на город, джакузи и мини-баром".to_string(),
                price_per_night: 150,
                capacity: 2,
            },
            Room {
                id: 2,
                title: "Стандарт".to_string(),
                description: "Удобный стандартный номер с всеми необходимыми удобствами".to_string(),
                price_per_night: 100,
                capacity: 2,
            },
            Room {
                id: 3,
                title: "Семейный".to_string(),
                description: "Большой семейный номер с двумя спальнями и гостиной".to_string(),
                price_per_night: 200,
                capacity: 4,
            },
            Room {
                id: 4,
                title: "Эконом".to_string(),
                description: "Компактный и доступный номер для одного или двух гостей".to_string(),
                price_per_night: 70,
                capacity: 2,
            },
            Room {
                id: 5,
                title: "Люкс + Люкс".to_string(),
                description: "Двухъярусная люкс-сюита с премиум сервисом".to_string(),
                price_per_night: 300,
                capacity: 6,
            },
        ];

        RoomService {
            rooms: Arc::new(Mutex::new(rooms)),
            last_id: Arc::new(Mutex::new(5)),
        }
    }

    /// Получить все комнаты
    pub fn get_all_rooms(&self) -> Vec<Room> {
        self.rooms.lock().unwrap().clone()
    }

    /// Получить комнату по ID
    pub fn get_room_by_id(&self, id: i64) -> Option<Room> {
        self.rooms.lock().unwrap().iter().find(|r| r.id == id).cloned()
    }

    /// Создать новый номер
    pub fn create_room(&self, req: CreateRoomRequest) -> Room {
        let mut last_id = self.last_id.lock().unwrap();
        *last_id += 1;
        let id = *last_id;

        let room = Room {
            id,
            title: req.title,
            description: req.description,
            price_per_night: req.price_per_night,
            capacity: req.capacity,
        };

        self.rooms.lock().unwrap().push(room.clone());
        room
    }

    /// Обновить номер
    pub fn update_room(&self, id: i64, req: UpdateRoomRequest) -> Result<Room, String> {
        let mut rooms = self.rooms.lock().unwrap();
        if let Some(room) = rooms.iter_mut().find(|r| r.id == id) {
            room.title = req.title;
            room.description = req.description;
            room.price_per_night = req.price_per_night;
            room.capacity = req.capacity;
            Ok(room.clone())
        } else {
            Err("Номер не найден".to_string())
        }
    }

    /// Удалить номер
    pub fn delete_room(&self, id: i64) -> Result<(), String> {
        let mut rooms = self.rooms.lock().unwrap();
        let len_before = rooms.len();
        rooms.retain(|r| r.id != id);
        if rooms.len() < len_before {
            Ok(())
        } else {
            Err("Номер не найден".to_string())
        }
    }
}
