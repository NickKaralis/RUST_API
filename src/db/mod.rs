pub(crate) mod users;

use mongodb::{bson::doc, Client, Database};

pub(crate) async fn connect(
    uri: &str,
    database_name: &str,
) -> mongodb::error::Result<Database> {
    let client = Client::with_uri_str(uri).await?;
    let database = client.database(database_name);

    database.run_command(doc! { "ping": 1 }).await?;

    Ok(database)
}