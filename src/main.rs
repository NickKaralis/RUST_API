mod db;
mod error;
mod handler;
mod jwt;
mod middleware;
mod rate_limit;
mod routes;
mod session;
mod state;

use state::AppState;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    dotenvy::dotenv().ok();
    let mongo_uri = std::env::var("MONGODB_URI").expect("MONGODB_URI missing");

    let database = db::connect(&mongo_uri, "portfolio")
        .await
        .map_err(std::io::Error::other)?;

    let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL missing");

    let redis_client = redis::Client::open(redis_url).map_err(std::io::Error::other)?;

    let redis = redis_client
        .get_connection_manager()
        .await
        .map_err(std::io::Error::other)?;

    let state = AppState::new(database, redis);

    let addr = "127.0.0.1:8000";
    let listener = TcpListener::bind(addr).await.map_err(|err| {
        std::io::Error::new(err.kind(), format!("Failed to bind to port {addr} : {err}"))
    })?;

    let app = routes::create_routes(state);
    println!("Server running");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("Did not start");

    Ok(())
}
