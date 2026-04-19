use crate::dto::User;
use sqlx::PgPool;

/// Модель пользователя — работает напрямую с PostgreSQL
#[derive(Clone)]
pub struct UserModel {
    pool: PgPool,
}

impl UserModel {
    pub fn new(pool: PgPool) -> Self {
        UserModel { pool }
    }

    /// Получить всех пользователей
    pub async fn get_all_users(&self) -> Vec<User> {
        sqlx::query_as::<_, User>(
            "SELECT id, first_name, last_name, email, password, role, phone, passport_data FROM users ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default()
    }

    /// Получить пользователя по ID
    pub async fn get_user_by_id(&self, id: i64) -> Option<User> {
        sqlx::query_as::<_, User>(
            "SELECT id, first_name, last_name, email, password, role, phone, passport_data FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .unwrap_or(None)
    }

    /// Получить пользователя по email
    pub async fn get_user_by_email(&self, email: &str) -> Option<User> {
        sqlx::query_as::<_, User>(
            "SELECT id, first_name, last_name, email, password, role, phone, passport_data FROM users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .unwrap_or(None)
    }

    /// Создать нового пользователя
    pub async fn create_user(
        &self,
        first_name: String,
        last_name: String,
        email: String,
        password: String,
    ) -> Result<User, String> {
        if self.get_user_by_email(&email).await.is_some() {
            return Err("Email уже существует".to_string());
        }

        sqlx::query_as::<_, User>(
            "INSERT INTO users (first_name, last_name, email, password, role)
             VALUES ($1, $2, $3, $4, 'user')
             RETURNING id, first_name, last_name, email, password, role, phone, passport_data",
        )
        .bind(first_name)
        .bind(last_name)
        .bind(email)
        .bind(password)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| e.to_string())
    }

    /// Обновить пользователя
    pub async fn update_user(
        &self,
        id: i64,
        first_name: String,
        last_name: String,
        email: String,
        phone: Option<String>,
        passport_data: Option<String>,
    ) -> Result<User, String> {
        sqlx::query_as::<_, User>(
            "UPDATE users SET first_name = $1, last_name = $2, email = $3, phone = $4, passport_data = $5
             WHERE id = $6
             RETURNING id, first_name, last_name, email, password, role, phone, passport_data",
        )
        .bind(first_name)
        .bind(last_name)
        .bind(email)
        .bind(phone)
        .bind(passport_data)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Пользователь не найден".to_string())
    }

    /// Удалить пользователя (нельзя удалить администратора)
    pub async fn delete_user(&self, id: i64) -> Result<(), String> {
        match self.get_user_by_id(id).await {
            Some(user) if user.role == "admin" => {
                return Err("Нельзя удалить администратора".to_string())
            }
            None => return Err("Пользователь не найден".to_string()),
            _ => {}
        }

        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Проверить пароль пользователя
    pub async fn verify_password(&self, email: &str, password: &str) -> Result<User, String> {
        match self.get_user_by_email(email).await {
            Some(user) if user.password == password => Ok(user),
            Some(_) => Err("Неверный пароль".to_string()),
            None => Err("Пользователь не найден".to_string()),
        }
    }
}
