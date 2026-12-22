use argon2::{
    password_hash::PasswordHasher,
    Argon2,
};

use mongodb::{
    bson::{doc, Document, DateTime},
    options::IndexOptions,
    Client, IndexModel,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    // Load environment variables
    dotenvy::dotenv().ok();

    let uri = std::env::var("MONGODB_URI")?;

    let email = std::env::var("ADMIN_EMAIL")?
        .trim()
        .to_ascii_lowercase();

    if email.is_empty()
        || email.len() > 254
        || !email.is_ascii()
        || !email.contains('@')
    {
        return Err("Invalid ADMIN_EMAIL".into());
    }

    // Connect to MongoDB
    let client = Client::with_uri_str(&uri).await?;

    let users = client
        .database("portfolio")
        .collection::<Document>("users");

    // Ensure emails are unique
    let index = IndexModel::builder()
        .keys(doc! { "email_normalized": 1 })
        .options(
            IndexOptions::builder()
                .name("users_email_unique".to_string())
                .unique(true)
                .build()
        )
        .build();

    users.create_index(index).await?;

    // Prevent accidental administrator duplication
    if users.find_one(doc! {
        "email_normalized": email.as_str()
    }).await?.is_some() {
        return Err("Administrator already exists".into());
    }

    // Obtain password securely
    let password = rpassword::prompt_password(
        "Enter administrator password: "
    )?;

    // Validate password length
    if password.len() > 1024
        || password.chars().count() < 15
    {
        return Err("Invalid password length".into());
    }

    // Confirm password
    let confirmation = rpassword::prompt_password(
        "Confirm administrator password: "
    )?;

    if password != confirmation {
        return Err("Passwords do not match".into());
    }

    drop(confirmation);

    // Generate Argon2 password hash
    let password_hash = Argon2::default()
        .hash_password(password.as_bytes())
        .map_err(|_| "Password hashing failed")?
        .to_string();

    drop(password);

    // Insert administrator document
    users.insert_one(doc! {
        "email_normalized": email.as_str(),
        "password_hash": password_hash,
        "role": "admin",
        "created_at": DateTime::now(),
    }).await?;

    println!("Administrator successfully created: {email}");

    Ok(())
}