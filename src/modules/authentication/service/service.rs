use crate::modules::authentication::schemas::schemas::{LoginRequest, NewUser};
use crate::modules::authentication::repository::repository::UserRepository;
use crate::modules::authentication::security::token::{generate_access_token, generate_refresh_token};
use crate::modules::authentication::utils::hasher::{hash_password, verify_password};
use sea_orm::DatabaseConnection;

pub struct AuthService;

impl AuthService {
    /// Register a new user
    pub async fn register_user(
        db: &DatabaseConnection,
        new_user: &NewUser,
    ) -> Result<(), sea_orm::DbErr> {
        let password = hash_password(&new_user.password);

        UserRepository::insert_user(
            db,
            &new_user.name,
            &new_user.email,
            &password,
        ).await
    }

    /// Get all users
    pub async fn get_all_users(
        db: &DatabaseConnection,
    ) -> Result<Vec<crate::modules::authentication::model::Model>, sea_orm::DbErr> {
        UserRepository::fetch_all_users(db).await
    }

    /// Login user and return tokens
    pub async fn login(
        db: &DatabaseConnection,
        login_request: &LoginRequest,
    ) -> Result<(String, String), sea_orm::DbErr> {
        let user = UserRepository::get_user_by_email(db, &login_request.email).await?;
        
        if verify_password(&login_request.password, &user.password) {
            let access_token = generate_access_token(&login_request.email);
            let refresh_token = generate_refresh_token();
            Ok((access_token, refresh_token))
        } else {
            Err(sea_orm::DbErr::Custom("Invalid credentials".to_string()))
        }
    }

    /// Get user by email
    pub async fn get_user_by_email(
        db: &DatabaseConnection,
        email: &str,
    ) -> Result<crate::modules::authentication::model::Model, sea_orm::DbErr> {
        UserRepository::get_user_by_email(db, email).await
    }

    /// Get user by ID
    pub async fn get_user_by_id(
        db: &DatabaseConnection,
        id: uuid::Uuid,
    ) -> Result<crate::modules::authentication::model::Model, sea_orm::DbErr> {
        UserRepository::get_user_by_id(db, id).await
    }
}
