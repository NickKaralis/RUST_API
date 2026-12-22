use axum::response::Html; 
const VER_EMAIL: &str = include_str!("../../templates/verify_email.html");
pub(crate) async fn verify_email() -> Html<&'static str> { 
    Html(VER_EMAIL)
}

pub(crate) async fn email_verification_page() -> Html<&'static str> { 
    Html(VER_EMAIL)
}
