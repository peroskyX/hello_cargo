use crate::{GatewayError, Result};
use serde::Deserialize;
use std::{collections::HashMap, fs, path::Path, time::Duration};

#[derive(Debug, Clone, Deserialize)]
pub struct GatewayConfig {
    pub server: ServerConfig,
    pub jwt: Option<JwtConfig>,
    pub rate_limit: RateLimitConfig,
    pub cache: CacheConfig,
    pub upstream_pools: HashMap<String, UpstreamPoolConfig>,
    pub routes: Vec<RouteConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub listen_addr: String,
    #[serde(default = "default_request_timeout_ms")]
    pub request_timeout_ms: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub secret: String,
    pub issuer: Option<String>,
    pub audience: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RateLimitConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_max_requests")]
    pub max_requests: u64,
    #[serde(default = "default_window_seconds")]
    pub window_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CacheConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_cache_ttl_seconds")]
    pub default_ttl_seconds: u64,
    #[serde(default = "default_cache_entries")]
    pub max_entries: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpstreamPoolConfig {
    pub backends: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RouteConfig {
    pub name: String,
    pub path_prefix: String,
    pub upstream_pool: String,
    #[serde(default)]
    pub auth_required: bool,
    #[serde(default)]
    pub cache_enabled: bool,
    #[serde(default)]
    pub allow_cache_for_authenticated: bool,
    #[serde(default = "default_true")]
    pub rate_limit_enabled: bool,
    pub cache_ttl_seconds: Option<u64>,
}

impl GatewayConfig {
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self> {
        let contents = fs::read_to_string(path.as_ref()).map_err(|error| {
            GatewayError::config(format!(
                "failed to read config file {}: {error}",
                path.as_ref().display()
            ))
        })?;
        let config: Self =
            toml::from_str(&contents).map_err(|error| GatewayError::config(error.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        if self.routes.is_empty() {
            return Err(GatewayError::config("at least one route must be configured"));
        }

        for route in &self.routes {
            if !route.path_prefix.starts_with('/') {
                return Err(GatewayError::config(format!(
                    "route '{}' must start path_prefix with '/'",
                    route.name
                )));
            }

            let pool = self.upstream_pools.get(&route.upstream_pool).ok_or_else(|| {
                GatewayError::config(format!(
                    "route '{}' references missing upstream pool '{}'",
                    route.name, route.upstream_pool
                ))
            })?;

            if pool.backends.is_empty() {
                return Err(GatewayError::config(format!(
                    "upstream pool '{}' must contain at least one backend",
                    route.upstream_pool
                )));
            }

            if route.auth_required && self.jwt.as_ref().is_none_or(|jwt| !jwt.enabled) {
                return Err(GatewayError::config(format!(
                    "route '{}' requires JWT auth but [jwt] is missing or disabled",
                    route.name
                )));
            }
        }

        if self.rate_limit.enabled && self.rate_limit.window_seconds == 0 {
            return Err(GatewayError::config(
                "rate_limit.window_seconds must be greater than 0",
            ));
        }

        if self.cache.enabled && self.cache.max_entries == 0 {
            return Err(GatewayError::config(
                "cache.max_entries must be greater than 0 when cache is enabled",
            ));
        }

        Ok(())
    }

    pub fn request_timeout(&self) -> Duration {
        Duration::from_millis(self.server.request_timeout_ms)
    }

    pub fn match_route(&self, path: &str) -> Option<&RouteConfig> {
        self.routes
            .iter()
            .filter(|route| path.starts_with(&route.path_prefix))
            .max_by_key(|route| route.path_prefix.len())
    }
}

fn default_true() -> bool {
    true
}

fn default_request_timeout_ms() -> u64 {
    5_000
}

fn default_max_requests() -> u64 {
    60
}

fn default_window_seconds() -> u64 {
    60
}

fn default_cache_ttl_seconds() -> u64 {
    15
}

fn default_cache_entries() -> usize {
    256
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> GatewayConfig {
        GatewayConfig {
            server: ServerConfig {
                listen_addr: "127.0.0.1:3000".into(),
                request_timeout_ms: 5_000,
            },
            jwt: Some(JwtConfig {
                enabled: true,
                secret: "secret".into(),
                issuer: None,
                audience: None,
            }),
            rate_limit: RateLimitConfig {
                enabled: true,
                max_requests: 10,
                window_seconds: 60,
            },
            cache: CacheConfig {
                enabled: true,
                default_ttl_seconds: 10,
                max_entries: 128,
            },
            upstream_pools: HashMap::from([(
                "api".into(),
                UpstreamPoolConfig {
                    backends: vec!["http://127.0.0.1:4000".into()],
                },
            )]),
            routes: vec![
                RouteConfig {
                    name: "root".into(),
                    path_prefix: "/".into(),
                    upstream_pool: "api".into(),
                    auth_required: false,
                    cache_enabled: false,
                    allow_cache_for_authenticated: false,
                    rate_limit_enabled: true,
                    cache_ttl_seconds: None,
                },
                RouteConfig {
                    name: "v1".into(),
                    path_prefix: "/api".into(),
                    upstream_pool: "api".into(),
                    auth_required: true,
                    cache_enabled: false,
                    allow_cache_for_authenticated: false,
                    rate_limit_enabled: true,
                    cache_ttl_seconds: None,
                },
            ],
        }
    }

    #[test]
    fn longest_prefix_route_wins() {
        let config = sample_config();

        let route = config.match_route("/api/users").expect("route");

        assert_eq!(route.name, "v1");
    }

    #[test]
    fn config_validation_rejects_missing_pool() {
        let mut config = sample_config();
        config.routes[0].upstream_pool = "missing".into();

        let error = config.validate().expect_err("validation should fail");

        assert!(error.to_string().contains("missing upstream pool"));
    }
}
