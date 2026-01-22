use axum::{
    extract::{Path, State},
    Json,
};
use std::{sync::Arc, time::Duration};
use tokio::time::sleep;

use crate::{
    cache::{delete_cache, get_cache, set_cache},
    models::{Article, CreateArticle},
    AppState,
};

const CACHE_KEY: &str = "articles:all:v1";

/* GET /articles */
pub async fn get_articles(
    State(state): State<Arc<AppState>>,
) -> Json<Vec<Article>> {

    if let Ok(Some(cached)) = get_cache(&state.redis, CACHE_KEY).await {
        let articles: Vec<Article> = serde_json::from_str(&cached).unwrap();
        return Json(articles);
    }

    sleep(Duration::from_millis(400)).await;

    let articles = sqlx::query_as::<_, Article>(
        "SELECT * FROM articles ORDER BY created_at DESC LIMIT 10",
    )
    .fetch_all(&state.db)
    .await
    .unwrap();

    let json = serde_json::to_string(&articles).unwrap();
    let _ = set_cache(&state.redis, CACHE_KEY, &json).await;

    Json(articles)
}

/* POST /articles */
pub async fn create_article(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateArticle>,
) -> &'static str {

    sqlx::query(
        "INSERT INTO articles (heading, description, image_url, status)
         VALUES ($1,$2,$3,$4)",
    )
    .bind(payload.heading)
    .bind(payload.description)
    .bind(payload.image_url)
    .bind(payload.status)
    .execute(&state.db)
    .await
    .unwrap();

    let _ = delete_cache(&state.redis, CACHE_KEY).await;

    "Article created"
}

/* PUT /articles/:id */
pub async fn update_article(
    Path(id): Path<i32>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateArticle>,
) -> &'static str {

    sqlx::query(
        "UPDATE articles
         SET heading=$1, description=$2, image_url=$3, status=$4
         WHERE id=$5",
    )
    .bind(payload.heading)
    .bind(payload.description)
    .bind(payload.image_url)
    .bind(payload.status)
    .bind(id)
    .execute(&state.db)
    .await
    .unwrap();

    let _ = delete_cache(&state.redis, CACHE_KEY).await;

    "Article updated"
}

/* POST /cache/articles/invalidate */
pub async fn invalidate_cache(
    State(state): State<Arc<AppState>>,
) -> &'static str {

    let _ = delete_cache(&state.redis, CACHE_KEY).await;
    "Cache invalidated"
}
