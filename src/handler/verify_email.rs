use axum::response::Html; 
const ver_email: &str = include_str!("../../templates/verify_email.html");
pub(crate) async fn verify_email() -> Html<&'static str> { 
    Html(ver_email)
}

pub(crate) async fn email_verification_page() -> Html<&'static str> { 
    Html(ver_email)
}
