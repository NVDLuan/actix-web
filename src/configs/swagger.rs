use crate::modules::authentication::handler::auth::*;
use crate::modules::authentication::schemas::schemas::*;
use actix_web::web;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
#[derive(OpenApi)]
#[openapi(
    paths(
        register_user,
        get_all_users,
        login,
        refresh_token,
        forgot_password,
        reset_password,
        change_password,
        update_profile
    ),
    components(schemas(
        NewUser,
        LoginRequest,
        LoginResponse,
        RefreshTokenRequest,
        TokenResponse,
        ForgotPasswordRequest,
        ResetPasswordRequest,
        ChangePasswordRequest,
        UpdateProfileRequest,
        UserResponse
    ))
)]
pub struct ApiDoc;

pub fn swagger_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(SwaggerUi::new("/docs/{_:.*}").url("/api-docs/openapi.json", ApiDoc::openapi()));
}
