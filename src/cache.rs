use redis::{Client, AsyncCommands};

pub type RedisClient = Client;

pub async fn get_redis_client(redis_url: &str) -> RedisClient {
    Client::open(redis_url).expect("Failed to connect to Redis")
}

pub async fn get_cache(
    client: &RedisClient,
    key: &str,
) -> redis::RedisResult<Option<String>> {
    let mut conn = client.get_async_connection().await?;
    conn.get(key).await
}

pub async fn set_cache(
    client: &RedisClient,
    key: &str,
    value: &str,
) -> redis::RedisResult<()> {
    let mut conn = client.get_async_connection().await?;
    conn.set(key, value).await
}

pub async fn delete_cache(
    client: &RedisClient,
    key: &str,
) -> redis::RedisResult<()> {
    let mut conn = client.get_async_connection().await?;
    conn.del(key).await
}
