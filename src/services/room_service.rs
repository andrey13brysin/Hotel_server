use crate::dto::Room;

/// Service слой для работы с комнатами
#[derive(Clone)]
pub struct RoomService;

impl RoomService {
    pub fn new() -> Self {
        RoomService
    }

    /// Получить все комнаты
    pub fn get_all_rooms(&self) -> Vec<Room> {
        vec![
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
        ]
    }

    /// Получить комнату по ID
    pub fn get_room_by_id(&self, id: i64) -> Option<Room> {
        self.get_all_rooms().into_iter().find(|r| r.id == id)
    }

    /// Получить комнаты по вместимости
    pub fn get_rooms_by_capacity(&self, min_capacity: u32) -> Vec<Room> {
        self.get_all_rooms()
            .into_iter()
            .filter(|r| r.capacity >= min_capacity)
            .collect()
    }

    /// Получить комнаты по цене
    pub fn get_rooms_by_price_range(&self, min_price: u32, max_price: u32) -> Vec<Room> {
        self.get_all_rooms()
            .into_iter()
            .filter(|r| r.price_per_night >= min_price && r.price_per_night <= max_price)
            .collect()
    }
}
