use axum::response::Html; 
const VERIF_SUCCESS: &str = include_str!("../../templates/verification_success.html");
pub(crate) async fn verification_success() -> Html<&'static str> { 
    Html(VERIF_SUCCESS)
}