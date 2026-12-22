use axum::response::Html; 
const index_html: &str = include_str!("../../templates/index.html");

pub(crate) async fn home(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Response {

        let token = match jar.get("session") {
        Some(cookie) => cookie.value(),
        None => return Redirect::to("/auth").into_response(),
    };

    match state.jwt.validate(token) {
        Ok(_) => Html(index_html).into_response(),
        Err(_) => Redirect::to("/auth").into_response(),
    }
}