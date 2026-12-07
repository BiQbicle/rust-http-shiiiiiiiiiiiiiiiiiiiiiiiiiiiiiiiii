#[derive(serde::Serialize, sqlx::FromRow)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
}
#[derive(serde::Deserialize)]
pub struct NewBook {
    pub title: String,
    pub author: String,
}
