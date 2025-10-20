use crate::configs::database::DbPool;
use crate::modules::authentication::schemas::schemas::{LoginRequest, NewUser};
use crate::modules::authentication::service::service::AuthService;
use actix_web::cookie::Cookie;
use actix_web::{web, HttpResponse};
use serde_json::json;
use tracing::info;

#[utoipa::path(
    post,
    path = "/auth/register",
    tag = "Auth",
    responses(
        (status = 200, description = "User Registered Successfully")
    )
)]
pub async fn register_user(pool: web::Data<DbPool>, user: web::Json<NewUser>) -> HttpResponse {
    let new_user = user.into_inner();
    
    match AuthService::register_user(pool.get_ref(), &new_user).await {
        Ok(_) => HttpResponse::Created().json("Đăng ký thành công"),
        Err(err) => HttpResponse::InternalServerError()
            .json(json!({ "message": "ERROR", "BUGS": err.to_string().as_str() })),
    }
}

#[utoipa::path(
    get,
    path = "/auth/users",
    tag = "Auth",
    responses(
        (status = 200, description = "List of Users Retrieved")
    )
)]
pub async fn get_all_users(pool: web::Data<DbPool>) -> HttpResponse {
    match AuthService::get_all_users(pool.get_ref()).await {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(_) => HttpResponse::InternalServerError().json("Lỗi khi lấy danh sách users"),
    }
}

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Auth",
    responses(
        (status = 200, description = "User login Successfully")
    )
)]
pub async fn login(pool: web::Data<DbPool>, req: web::Json<LoginRequest>) -> HttpResponse {
    info!("Handler: call login");
    
    match AuthService::login(pool.get_ref(), &req).await {
        Ok((access_token, refresh_token)) => {
            info!("set cookie");
            let access_cookie = Cookie::build("access_token", access_token)
                .path("/")
                .http_only(true)
                .secure(true)
                .finish();

            let refresh_cookie = Cookie::build("refresh_token", refresh_token)
                .path("/")
                .http_only(true)
                .secure(true)
                .finish();

            HttpResponse::Ok()
                .cookie(access_cookie)
                .cookie(refresh_cookie)
                .json("Login successful")
        }
        Err(_) => HttpResponse::Unauthorized().json("Invalid credentials"),
    }
}
