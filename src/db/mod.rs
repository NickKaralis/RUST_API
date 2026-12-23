pub(crate) mod users;

use mongodb::{Client, Database, bson::doc};

pub(crate) async fn connect(uri: &str, database_name: &str) -> mongodb::error::Result<Database> {
    let client = Client::with_uri_str(uri).await?;
    let database = client.database(database_name);

    database.run_command(doc! { "ping": 1 }).await?;

    Ok(database)
}
