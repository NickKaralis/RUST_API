use axum::{Extension, extract::State, response::Html};
use std::sync::LazyLock;

use crate::jwt::Claims;
use crate::state::AppState;

const INDEX_HTML: &str =
    include_str!("../../templates/index.html");

const ADMIN_NAV: &str = r#"
    <a href="/create">Create account</a>
"#;

const ADMIN_SECTION: &str = r#"
    <section class="administration-section">

        <h2 class="section-heading">Administration</h2>

        <div class="dashboard-grid">

            <article class="dashboard-card">

                <h2>User management</h2>

                <p>
                    Create new accounts and manage access
                    to the platform.
                </p>

                <a href="/create" class="button">
                    Create account
                </a>

            </article>

        </div>

    </section>
"#;

// Generate the administrator dashboard once.
static ADMIN_INDEX: LazyLock<String> = LazyLock::new(|| {
    INDEX_HTML
        .replace("<!-- ADMIN_NAV -->", ADMIN_NAV)
        .replace("<!-- ADMIN_SECTION -->", ADMIN_SECTION)
});

pub(crate) async fn home(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Html<&'static str> {

    if claims.admin && claims.sub.as_str() == state.admin_email.as_ref() {
        Html(ADMIN_INDEX.as_str())
    } else {
        Html(INDEX_HTML)
    }
}