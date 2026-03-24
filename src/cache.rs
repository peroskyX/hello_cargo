use axum::{
    body::Body,
    http::{HeaderMap, Method, StatusCode, Uri},
    response::Response,
};
use bytes::Bytes;
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub struct ProxiedResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl ProxiedResponse {
    pub fn into_response(self) -> Response {
        let mut response = Response::new(Body::from(self.body));
        *response.status_mut() = self.status;
        *response.headers_mut() = self.headers;
        response
    }
}

#[derive(Debug)]
pub struct ResponseCache {
    enabled: bool,
    default_ttl: Duration,
    max_entries: usize,
    state: Mutex<CacheState>,
}

#[derive(Debug)]
struct CacheState {
    entries: HashMap<String, CacheEntry>,
    order: VecDeque<String>,
}

#[derive(Debug, Clone)]
struct CacheEntry {
    response: ProxiedResponse,
    expires_at: Instant,
}

impl ResponseCache {
    pub fn new(enabled: bool, default_ttl: Duration, max_entries: usize) -> Self {
        Self {
            enabled,
            default_ttl,
            max_entries,
            state: Mutex::new(CacheState {
                entries: HashMap::new(),
                order: VecDeque::new(),
            }),
        }
    }

    pub async fn get(&self, key: &str) -> Option<ProxiedResponse> {
        if !self.enabled {
            return None;
        }

        let mut state = self.state.lock().await;

        if let Some(entry) = state.entries.get(key) {
            if entry.expires_at > Instant::now() {
                return Some(entry.response.clone());
            }
        }

        state.entries.remove(key);
        state.order.retain(|existing| existing != key);
        None
    }

    pub async fn insert(
        &self,
        key: String,
        response: ProxiedResponse,
        ttl_override: Option<Duration>,
    ) {
        if !self.enabled {
            return;
        }

        let expires_at = Instant::now() + ttl_override.unwrap_or(self.default_ttl);
        let mut state = self.state.lock().await;

        state.order.retain(|existing| existing != &key);
        state.order.push_back(key.clone());
        state.entries.insert(
            key,
            CacheEntry {
                response,
                expires_at,
            },
        );

        while state.entries.len() > self.max_entries {
            if let Some(oldest) = state.order.pop_front() {
                state.entries.remove(&oldest);
            } else {
                break;
            }
        }
    }
}

pub fn should_cache(method: &Method, route_cache_enabled: bool, authenticated: bool) -> bool {
    method == Method::GET && route_cache_enabled && !authenticated
}

pub fn cache_key(method: &Method, uri: &Uri) -> String {
    format!("{method}:{}", uri)
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::HeaderValue;

    #[tokio::test]
    async fn returns_cached_entry_until_ttl_expires() {
        let cache = ResponseCache::new(true, Duration::from_millis(25), 4);
        let mut headers = HeaderMap::new();
        headers.insert("x-cacheable", HeaderValue::from_static("yes"));

        cache
            .insert(
                "GET:/demo".into(),
                ProxiedResponse {
                    status: StatusCode::OK,
                    headers: headers.clone(),
                    body: Bytes::from_static(b"hello"),
                },
                None,
            )
            .await;

        let cached = cache.get("GET:/demo").await.expect("cached");
        assert_eq!(cached.body, Bytes::from_static(b"hello"));

        tokio::time::sleep(Duration::from_millis(40)).await;
        assert!(cache.get("GET:/demo").await.is_none());
    }
}
