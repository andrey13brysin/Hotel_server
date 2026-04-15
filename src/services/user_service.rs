use crate::models::user_model::UserModel;
use crate::dto::{User, LoginRequest, LoginResponse};
use std::sync::Arc;

/// Service слой для работы с пользователями
/// Содержит бизнес-логику между Controller и Model
#[derive(Clone)]
pub struct UserService {
    model: Arc<UserModel>,
}

impl UserService {
    pub fn new(model: Arc<UserModel>) -> Self {
        UserService { model }
    }

    /// Получить всех пользователей
    pub fn get_all_users(&self) -> Vec<User> {
        self.model.get_all_users()
    }

    /// Получить пользователя по ID
    pub fn get_user_by_id(&self, id: i64) -> Option<User> {
        self.model.get_user_by_id(id)
    }

    /// Логин пользователя (проверка email и пароля)
    pub fn login(&self, req: LoginRequest) -> Result<LoginResponse, String> {
        self.model.verify_password(&req.email, &req.password)
            .map(|user| LoginResponse {
                id: user.id,
                first_name: user.first_name,
                last_name: user.last_name,
                email: user.email,
                role: user.role,
                message: "Login successful".to_string(),
            })
    }

    /// Регистрация нового пользователя
    pub fn register(&self, first_name: String, last_name: String, email: String, password: String) -> Result<User, String> {
        // Проверяем что пароль не пустой
        if password.len() < 6 {
            return Err("Password must be at least 6 characters".to_string());
        }
        
        self.model.create_user(first_name, last_name, email, password)
    }

    /// Обновить профиль пользователя
    pub fn update_user(&self, id: i64, first_name: String, last_name: String, email: String) -> Result<User, String> {
        self.model.update_user(id, first_name, last_name, email)
    }

    /// Удалить пользователя
    pub fn delete_user(&self, id: i64) -> Result<(), String> {
        self.model.delete_user(id)
    }
}
