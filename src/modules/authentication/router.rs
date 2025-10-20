use actix_web::web;
use crate::modules::authentication::handler::auth;

pub fn init_auth_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/auth")
        .route("/register", web::post().to(auth::register_user))
        .route("/users", web::get().to(auth::get_all_users))
        .route("/login", web::post().to(auth::login))
    );
}
