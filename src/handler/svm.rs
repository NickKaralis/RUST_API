use axum::{
    Extension,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
};

use crate::{jwt::Claims, state::AppState};

static RUNNING: AtomicBool = AtomicBool::new(false);

fn is_admin(state: &AppState, claims: &Claims) -> bool {
    claims.admin && claims.sub.as_str() == state.admin_email.as_ref()
}

// The frontend checks this before revealing the run button.
pub(crate) async fn control(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> StatusCode {
    if is_admin(&state, &claims) {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::FORBIDDEN
    }
}

fn launch() -> std::io::Result<Child> {
    fn required_path(name: &str) -> std::io::Result<PathBuf> {
        let value = std::env::var_os(name).ok_or_else(|| {
            std::io::Error::other(format!("{name} is not configured"))
        })?;
        let path = PathBuf::from(value);
        if !path.is_absolute() {
            return Err(std::io::Error::other(format!("{name} must be absolute")));
        }
        Ok(path)
    }

    let project = required_path("SVM_PROJECT_DIR")?;
    let python = required_path("SVM_PYTHON")?;

    // Same directory as the ServeDir route; resolve from Rust's working directory.
    let output = std::env::current_dir()?.join("static/projects/svm/data");
    Command::new(python)
        .arg(project.join("svm_dashboard/run_live.py"))
        .arg("--output")
        .arg(output)
        .current_dir(project)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

pub(crate) async fn run(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Response {
    if !is_admin(&state, &claims) {
        return StatusCode::FORBIDDEN.into_response();
    }

    // Avoid starting another worker while this Rust process is tracking one.
    if RUNNING.swap(true, Ordering::AcqRel) {
        return StatusCode::CONFLICT.into_response();
    }

    match launch() {
        Ok(mut child) => {
            // Waiting is blocking; keep it off the Axum async executor.
            tokio::task::spawn_blocking(move || {
                let _ = child.wait();
                RUNNING.store(false, Ordering::Release);
            });
            StatusCode::ACCEPTED.into_response()
        }
        Err(error) => {
            RUNNING.store(false, Ordering::Release);
            eprintln!("SVM runner could not start: {error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
