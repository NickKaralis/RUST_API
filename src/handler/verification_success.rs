use axum::response::Html; 
const verif_success: &str = include_str!("../../templates/verification_success.html");
pub(crate) async fn verification_success() -> Html<&'static str> { 
    Html(verif_success)
}