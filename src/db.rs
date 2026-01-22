use sqlx::{Pool, Postgres};

pub type DbPool = Pool<Postgres>;

pub async fn get_db_pool(database_url: &str) -> DbPool {
    Pool::connect(database_url)
        .await
        .expect("Failed to connect to Postgres")
}
