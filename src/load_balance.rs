use crate::{GatewayError, Result, config::GatewayConfig};
use std::{
    collections::HashMap,
    sync::atomic::{AtomicUsize, Ordering},
};

#[derive(Debug)]
pub struct LoadBalancer {
    counters: HashMap<String, AtomicUsize>,
}

impl LoadBalancer {
    pub fn new(config: &GatewayConfig) -> Self {
        let counters = config
            .upstream_pools
            .keys()
            .map(|name| (name.clone(), AtomicUsize::new(0)))
            .collect();

        Self { counters }
    }

    pub fn next_backend(&self, pool_name: &str, backends: &[String]) -> Result<String> {
        if backends.is_empty() {
            return Err(GatewayError::NoBackend(pool_name.to_string()));
        }

        let counter = self
            .counters
            .get(pool_name)
            .ok_or_else(|| GatewayError::NoBackend(pool_name.to_string()))?;
        let index = counter.fetch_add(1, Ordering::Relaxed);

        Ok(backends[index % backends.len()].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        CacheConfig, GatewayConfig, RateLimitConfig, RouteConfig, ServerConfig, UpstreamPoolConfig,
    };

    #[test]
    fn rotates_through_pool_members() {
        let config = GatewayConfig {
            server: ServerConfig {
                listen_addr: "127.0.0.1:3000".into(),
                request_timeout_ms: 5_000,
            },
            jwt: None,
            rate_limit: RateLimitConfig {
                enabled: false,
                max_requests: 10,
                window_seconds: 60,
            },
            cache: CacheConfig {
                enabled: false,
                default_ttl_seconds: 15,
                max_entries: 32,
            },
            upstream_pools: HashMap::from([(
                "api".into(),
                UpstreamPoolConfig {
                    backends: vec!["a".into(), "b".into()],
                },
            )]),
            routes: vec![RouteConfig {
                name: "root".into(),
                path_prefix: "/".into(),
                upstream_pool: "api".into(),
                auth_required: false,
                cache_enabled: false,
                allow_cache_for_authenticated: false,
                rate_limit_enabled: true,
                cache_ttl_seconds: None,
            }],
        };
        let balancer = LoadBalancer::new(&config);
        let pool = &config.upstream_pools["api"].backends;

        assert_eq!(balancer.next_backend("api", pool).expect("backend"), "a");
        assert_eq!(balancer.next_backend("api", pool).expect("backend"), "b");
        assert_eq!(balancer.next_backend("api", pool).expect("backend"), "a");
    }
}
