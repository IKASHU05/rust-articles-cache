use axum::{routing::{get, post, put}, Router};
use dotenvy::dotenv;
use std::{env, sync::Arc};

mod db;
mod cache;
mod models;
mod handlers;

use db::DbPool;
use cache::RedisClient;

pub struct AppState {
    pub db: DbPool,
    pub redis: RedisClient,
}
#[tokio::main]
async fn main() {
    dotenv().ok();

    let db_url = env::var("DATABASE_URL").unwrap();
    let redis_url = env::var("REDIS_URL").unwrap();

    let db = db::get_db_pool(&db_url).await;
    let redis = cache::get_redis_client(&redis_url).await;

    let state = Arc::new(AppState { db, redis });

    let app = Router::new()
        .route("/articles", get(handlers::get_articles))
        .route("/articles", post(handlers::create_article))
        .route("/articles/:id", put(handlers::update_article))
        .route(
            "/cache/articles/invalidate",
            post(handlers::invalidate_cache),
        )
        .with_state(state);

    println!("Server running on http://localhost:3000");

    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}