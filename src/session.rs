use redis::aio::ConnectionManager;
use std::time::Duration;

use crate::error::AppError;
use crate::jwt::Claims;

// Shared Redis command execution
async fn execute<T: redis::FromRedisValue>(
    redis: &ConnectionManager,
    command: &redis::Cmd,
) -> Result<T, AppError> {
    let mut connection = redis.clone();

    tokio::time::timeout(Duration::from_secs(1), command.query_async(&mut connection))
        .await
        .map_err(|_| AppError::ServiceUnavailable)?
        .map_err(|_| AppError::ServiceUnavailable)
}

// Register a session
pub(crate) async fn register(redis: &ConnectionManager, claims: &Claims) -> Result<(), AppError> {
    let key = format!("auth:session:{}", claims.jti);

    let mut command = redis::cmd("SET");

    command.arg(key).arg(1).arg("EXAT").arg(claims.exp);

    execute(redis, &command).await
}

// Verify a session is active
pub(crate) async fn is_active(redis: &ConnectionManager, jti: &str) -> Result<bool, AppError> {
    let key = format!("auth:session:{jti}");

    let mut command = redis::cmd("EXISTS");

    command.arg(key);

    execute(redis, &command).await
}

// Revoke a session
pub(crate) async fn revoke(redis: &ConnectionManager, jti: &str) -> Result<(), AppError> {
    let key = format!("auth:session:{jti}");

    let mut command = redis::cmd("DEL");

    command.arg(key);

    let _: u64 = execute(redis, &command).await?;

    Ok(())
}
