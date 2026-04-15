use crate::dto::User;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

pub struct UserModel {
    users: Arc<Mutex<HashMap<i64, User>>>,
    last_id: Arc<Mutex<i64>>,
}

impl UserModel {
    /// Создать новый инстанс UserModel
    pub fn new() -> Self {
        let mut users = HashMap::new();
        
        // Добавляем АДМИНИСТРАТОРА
        users.insert(1, User {
            id: 1,
            first_name: "Admin".to_string(),
            last_name: "User".to_string(),
            email: "admin@example.com".to_string(),
            password: "admin123".to_string(),
            role: "admin".to_string(),
        });
        
        // Добавляем обычного пользователя
        users.insert(2, User {
            id: 2,
            first_name: "John".to_string(),
            last_name: "Doe".to_string(),
            email: "john@example.com".to_string(),
            password: "password123".to_string(),
            role: "user".to_string(),
        });
        
        users.insert(3, User {
            id: 3,
            first_name: "Jane".to_string(),
            last_name: "Smith".to_string(),
            email: "jane@example.com".to_string(),
            password: "password456".to_string(),
            role: "user".to_string(),
        });

        UserModel {
            users: Arc::new(Mutex::new(users)),
            last_id: Arc::new(Mutex::new(3)),
        }
    }

    /// Получить всех пользователей
    pub fn get_all_users(&self) -> Vec<User> {
        let users = self.users.lock().unwrap();
        users.values().cloned().collect()
    }

    /// Получить пользователя по ID
    pub fn get_user_by_id(&self, id: i64) -> Option<User> {
        let users = self.users.lock().unwrap();
        users.get(&id).cloned()
    }

    /// Получить пользователя по email
    pub fn get_user_by_email(&self, email: &str) -> Option<User> {
        let users = self.users.lock().unwrap();
        users.values().find(|u| u.email == email).cloned()
    }

    /// Создать нового пользователя
    pub fn create_user(&self, first_name: String, last_name: String, email: String, password: String) -> Result<User, String> {
        // Проверяем что email уникален
        if self.get_user_by_email(&email).is_some() {
            return Err("Email уже существует".to_string());
        }

        let mut last_id = self.last_id.lock().unwrap();
        *last_id += 1;
        let id = *last_id;

        let user = User {
            id,
            first_name,
            last_name,
            email,
            password,
            role: "user".to_string(),  // Новые пользователи всегда имеют роль "user"
        };

        let mut users = self.users.lock().unwrap();
        users.insert(id, user.clone());

        Ok(user)
    }

    /// Обновить пользователя
    pub fn update_user(&self, id: i64, first_name: String, last_name: String, email: String) -> Result<User, String> {
        let mut users = self.users.lock().unwrap();
        
        if let Some(user) = users.get_mut(&id) {
            user.first_name = first_name;
            user.last_name = last_name;
            user.email = email;
            Ok(user.clone())
        } else {
            Err("Пользователь не найден".to_string())
        }
    }

    /// Удалить пользователя (нельзя удалить администратора)
    pub fn delete_user(&self, id: i64) -> Result<(), String> {
        let mut users = self.users.lock().unwrap();
        if let Some(user) = users.get(&id) {
            if user.role == "admin" {
                return Err("Нельзя удалить администратора".to_string());
            }
            users.remove(&id);
            Ok(())
        } else {
            Err("Пользователь не найден".to_string())
        }
    }

    /// Проверить пароль пользователя
    pub fn verify_password(&self, email: &str, password: &str) -> Result<User, String> {
        if let Some(user) = self.get_user_by_email(email) {
            if user.password == password {
                Ok(user)
            } else {
                Err("Неверный пароль".to_string())
            }
        } else {
            Err("Пользователь не найден".to_string())
        }
    }
}

impl Clone for UserModel {
    fn clone(&self) -> Self {
        UserModel {
            users: Arc::clone(&self.users),
            last_id: Arc::clone(&self.last_id),
        }
    }
}
