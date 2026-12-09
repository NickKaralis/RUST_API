use axum::response::Html; 
const verify_email: &str = include_str!("../../templates/verify_email.html");
pub(crate) async fn verify_email() -> Html<&'static str> { 
    Html(index_html)
}