use axum::response::Html; 
const verification_success: &str = include_str!("../../templates/verification_success.html");
pub(crate) async fn verification_success() -> Html<&'static str> { 
    Html(verification_success)
}