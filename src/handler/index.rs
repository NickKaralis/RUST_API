use axum::{
    Extension,
    response::Html,
};

use crate::jwt::Claims;

const INDEX_HTML: &str = include_str!("../../templates/index.html");

pub(crate) async fn home(
    Extension(_claims): Extension<Claims>,
) -> Html<&'static str> {
    Html(INDEX_HTML)
}