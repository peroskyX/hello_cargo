use crate::{
    GatewayError, Result,
    config::RateLimitConfig,
};
use std::{collections::HashMap, time::Instant};
use tokio::sync::Mutex;

#[derive(Debug)]
pub struct RateLimiter {
    max_requests: u64,
    window_seconds: u64,
    windows: Mutex<HashMap<String, WindowState>>,
}

#[derive(Debug, Clone)]
struct WindowState {
    started_at: Instant,
    count: u64,
}

impl RateLimiter {
    pub fn new(config: &RateLimitConfig) -> Self {
        Self {
            max_requests: config.max_requests,
            window_seconds: config.window_seconds,
            windows: Mutex::new(HashMap::new()),
        }
    }

    pub async fn check(&self, route_name: &str, client_key: &str) -> Result<()> {
        let key = format!("{route_name}:{client_key}");
        let now = Instant::now();
        let mut windows = self.windows.lock().await;
        let entry = windows.entry(key).or_insert_with(|| WindowState {
            started_at: now,
            count: 0,
        });

        if now.duration_since(entry.started_at).as_secs() >= self.window_seconds {
            entry.started_at = now;
            entry.count = 0;
        }

        if entry.count >= self.max_requests {
            return Err(GatewayError::RateLimited);
        }

        entry.count += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn enforces_limit_within_window() {
        let limiter = RateLimiter::new(&RateLimitConfig {
            enabled: true,
            max_requests: 2,
            window_seconds: 60,
        });

        limiter.check("api", "127.0.0.1").await.expect("first");
        limiter.check("api", "127.0.0.1").await.expect("second");
        let error = limiter
            .check("api", "127.0.0.1")
            .await
            .expect_err("third should fail");

        assert!(matches!(error, GatewayError::RateLimited));
    }
}
