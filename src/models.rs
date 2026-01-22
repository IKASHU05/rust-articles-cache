use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Serialize, Deserialize, FromRow)]
pub struct Article {
    pub id: i32,
    pub heading: String,
    pub description: String,
    pub image_url: String,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
pub struct CreateArticle {
    pub heading: String,
    pub description: String,
    pub image_url: String,
    pub status: String,
}
