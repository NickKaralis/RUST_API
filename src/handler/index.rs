use axum::response::Html; 
const index_html: &str = include_str!("../../templates/index.html");
pub(crate) async fn home() -> Html<&'static str> { 
    Html(index_html)
}