use redis::aio::ConnectionManager;
use std::{net::IpAddr, time::Duration};

use crate::error::AppError;

const IP_LIMIT: u64 = 60;
const ACCOUNT_LIMIT: u64 = 10;
const WINDOW_SECONDS: u64 = 60;

pub(crate) async fn check_login(
    redis: &ConnectionManager,
    ip: IpAddr,
    email: &str,
) -> Result<(), AppError> {
    let ip_key = format!("auth:limit:ip:{ip}");
    let account_key = format!("auth:limit:account:{email}");

    let script = r#"
        local ip_count = redis.call("INCR", KEYS[1])

        if ip_count == 1 then
            redis.call("EXPIRE", KEYS[1], ARGV[3])
        end

        if ip_count > tonumber(ARGV[1]) then
            return 0
        end

        local account_count = redis.call("INCR", KEYS[2])

        if account_count == 1 then
            redis.call("EXPIRE", KEYS[2], ARGV[3])
        end

        if account_count > tonumber(ARGV[2]) then
            return 0
        end

        return 1
    "#;

    let mut connection = redis.clone();

    let mut command = redis::cmd("EVAL");

    command
        .arg(script)
        .arg(2)
        .arg(ip_key)
        .arg(account_key)
        .arg(IP_LIMIT)
        .arg(ACCOUNT_LIMIT)
        .arg(WINDOW_SECONDS);

    let allowed: bool =
        tokio::time::timeout(Duration::from_secs(1), command.query_async(&mut connection))
            .await
            .map_err(|_| AppError::ServiceUnavailable)?
            .map_err(|_| AppError::ServiceUnavailable)?;

    if !allowed {
        return Err(AppError::TooManyRequests);
    }

    Ok(())
}
