use crate::models::user_model::UserModel;
use crate::dto::{User, LoginRequest, LoginResponse};
use std::sync::Arc;

/// Service слой для пользователей
#[derive(Clone)]
pub struct UserService {
    model: Arc<UserModel>,
}

impl UserService {
    pub fn new(model: Arc<UserModel>) -> Self {
        UserService { model }
    }

    pub async fn get_all_users(&self) -> Vec<User> {
        self.model.get_all_users().await
    }

    pub async fn get_user_by_id(&self, id: i64) -> Option<User> {
        self.model.get_user_by_id(id).await
    }

    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse, String> {
        self.model
            .verify_password(&req.email, &req.password)
            .await
            .map(|user| LoginResponse {
                id: user.id,
                first_name: user.first_name,
                last_name: user.last_name,
                email: user.email,
                role: user.role,
                phone: user.phone,
                passport_data: user.passport_data,
                message: "Login successful".to_string(),
            })
    }

    pub async fn register(
        &self,
        first_name: String,
        last_name: String,
        email: String,
        password: String,
    ) -> Result<User, String> {
        if password.len() < 6 {
            return Err("Пароль должен быть не менее 6 символов".to_string());
        }
        self.model.create_user(first_name, last_name, email, password).await
    }

    pub async fn update_user(
        &self,
        id: i64,
        first_name: String,
        last_name: String,
        email: String,
        phone: Option<String>,
        passport_data: Option<String>,
    ) -> Result<User, String> {
        self.model.update_user(id, first_name, last_name, email, phone, passport_data).await
    }

    pub async fn delete_user(&self, id: i64) -> Result<(), String> {
        self.model.delete_user(id).await
    }
}
