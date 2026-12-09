mod routes;
mod db;
mod states;
mod handler;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let addr = "127.0.0.1:8000";
    let listener = TcpListener::bind(addr).await.map_err(|err| { 
        std::io::Error::new(err.kind(), format!("Failed to bind to port {addr} : {err}"))
    })?;
    
    let app = routes::create_routes();
    println!("Server running");
    axum::serve(listener, app).await.expect("Did not start");

    Ok(())

}
