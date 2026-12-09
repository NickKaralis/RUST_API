use mongodb::Database

#[erive[clone]]
pub(crate) Struct AppState { 
    pub(crate) db: Database,

}