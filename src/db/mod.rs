pub(crate) mod users;

use mongodb::{Client, Database, bson::doc};
use mongodb::options::ClientOptions;
use std::time::Duration;

pub(crate) async fn connect(uri: &str, database_name: &str) -> mongodb::error::Result<Database> {
    let mut options = ClientOptions::parse(uri).await?;

    options.connect_timeout = Some(Duration::from_secs(3));

    options.server_selection_timeout = Some(Duration::from_secs(5));

    let client = Client::with_options(options)?;
    let database = client.database(database_name);

    database.run_command(doc! { "ping": 1 }).await?;

    Ok(database)
}
