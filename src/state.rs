use crate::jwt::JwtAuth;
use mongodb::Database;
use redis::aio::ConnectionManager;
use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) redis: ConnectionManager,
    pub(crate) db: Database,
    pub(crate) password_slots: Arc<Semaphore>,
    pub(crate) secure_cookie: bool,
    pub(crate) origin: String,
    pub(crate) jwt: Arc<JwtAuth>,
    pub(crate) admin_email: Arc<str>,
}

impl AppState {
    pub fn new(db: Database, redis: ConnectionManager) -> Self {
        let origin = std::env::var("APP_ORIGIN").expect("APP_ORIGIN missing");

        let secure_cookie = origin.starts_with("https://");

        assert!(
            secure_cookie || origin == "http://127.0.0.1:8000",
            "HTTPS required outside local development"
        );

        let admin_email = std::env::var("ADMIN_EMAIL")
            .expect("ADMIN_EMAIL missing")
            .trim()
            .to_ascii_lowercase();

        Self {
            db,
            password_slots: Arc::new(Semaphore::new(4)),
            secure_cookie,
            jwt: Arc::new(JwtAuth::new()),
            admin_email: Arc::from(admin_email),
            origin,
            redis,
        }
    }
}
