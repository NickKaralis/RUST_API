use serde::{Deserialize};
use mongodb::bson::{oid::ObjectId, DateTime};

#[derive(Deserialize)]
pub(crate) struct User { 

    pub(crate) id: ObjectId,
    pub(crate) email_normalized: String,
    pub(crate) password_hash: String,
    pub(crate) role: String,
    pub(crate) created_at: DateTime,

}