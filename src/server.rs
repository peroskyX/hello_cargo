use crate::{
    GatewayError, Result,
    auth::{JwtAuthenticator, VerifiedClaims},
    cache::{self, ProxiedResponse, ResponseCache},
    config::{GatewayConfig, RouteConfig},
    load_balance::LoadBalancer,
    proxy,
    rate_limit::RateLimiter,
};
use axum::{
    Router,
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{any, get},
};
use reqwest::Client;
use std::{net::SocketAddr, path::Path, sync::Arc, time::Duration};
use tokio::net::TcpListener;
use tracing::{info, warn};

#[derive(Debug)]
pub struct AppState {
    pub config: GatewayConfig,
    pub client: Client,
    pub load_balancer: LoadBalancer,
    pub rate_limiter: Option<RateLimiter>,
    pub cache: ResponseCache,
    pub authenticator: Option<JwtAuthenticator>,
}

impl AppState {
    pub fn from_config(config: GatewayConfig) -> Result<Self> {
        let client = Client::builder()
            .timeout(config.request_timeout())
            .build()
            .map_err(|error| GatewayError::internal(error.to_string()))?;

        let cache = ResponseCache::new(
            config.cache.enabled,
            Duration::from_secs(config.cache.default_ttl_seconds),
            config.cache.max_entries,
        );

        Ok(Self {
            load_balancer: LoadBalancer::new(&config),
            rate_limiter: config.rate_limit.enabled.then(|| RateLimiter::new(&config.rate_limit)),
            authenticator: config
                .jwt
                .as_ref()
                .filter(|jwt| jwt.enabled)
                .map(JwtAuthenticator::from_config),
            cache,
            client,
            config,
        })
    }
}

pub async fn run_from_path(path: impl AsRef<Path>) -> Result<()> {
    let config = GatewayConfig::load_from_file(path)?;
    let listener = TcpListener::bind(&config.server.listen_addr)
        .await
        .map_err(|error| GatewayError::internal(error.to_string()))?;
    let state = Arc::new(AppState::from_config(config)?);

    info!("gateway listening on {}", listener.local_addr().unwrap_or_else(|_| {
        "127.0.0.1:unknown"
            .parse()
            .expect("static socket addr should parse")
    }));

    serve(listener, state).await
}

pub async fn serve(listener: TcpListener, state: Arc<AppState>) -> Result<()> {
    axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .map_err(|error| GatewayError::internal(error.to_string()))
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .fallback(any(handle_gateway_request))
        .with_state(state)
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, "ok")
}

async fn ready() -> impl IntoResponse {
    (StatusCode::OK, "ready")
}

async fn handle_gateway_request(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    mut request: Request,
) -> Result<Response> {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let route = state
        .config
        .match_route(uri.path())
        .cloned()
        .ok_or_else(|| GatewayError::NotFound(uri.path().to_string()))?;

    let auth = authenticate_request(&state, &route, request.headers())?;
    if let Some(claims) = auth.clone() {
        request.extensions_mut().insert(claims);
    }

    if route.rate_limit_enabled {
        if let Some(limiter) = &state.rate_limiter {
            limiter.check(&route.name, &addr.ip().to_string()).await?;
        }
    }

    let cache_key = cache::cache_key(&method, &uri);
    let can_cache = cache::should_cache(&method, route.cache_enabled, auth.is_some())
        && (!route.auth_required || route.allow_cache_for_authenticated);

    if can_cache {
        if let Some(cached) = state.cache.get(&cache_key).await {
            return Ok(with_cache_header(cached, true));
        }
    }

    let backend = select_backend(&state, &route)?;
    let proxied = proxy::forward_request(&state.client, &backend, addr.ip(), auth.as_ref(), request)
        .await?;

    if can_cache && proxied.status.is_success() {
        let ttl = route.cache_ttl_seconds.map(Duration::from_secs);
        state.cache.insert(cache_key, proxied.clone(), ttl).await;
    }

    Ok(with_cache_header(proxied, false))
}

fn authenticate_request(
    state: &AppState,
    route: &RouteConfig,
    headers: &HeaderMap,
) -> Result<Option<VerifiedClaims>> {
    if !route.auth_required {
        return Ok(None);
    }

    let authenticator = state
        .authenticator
        .as_ref()
        .ok_or_else(|| GatewayError::config("auth is required but authenticator is missing"))?;

    authenticator.authenticate_headers(headers).map(Some)
}

fn select_backend(state: &AppState, route: &RouteConfig) -> Result<String> {
    let pool = state
        .config
        .upstream_pools
        .get(&route.upstream_pool)
        .ok_or_else(|| GatewayError::NoBackend(route.upstream_pool.clone()))?;

    state
        .load_balancer
        .next_backend(&route.upstream_pool, &pool.backends)
}

fn with_cache_header(response: ProxiedResponse, hit: bool) -> Response {
    let mut response = response.into_response();
    response.headers_mut().insert(
        "x-cache",
        if hit {
            "HIT".parse().expect("valid header")
        } else {
            "MISS".parse().expect("valid header")
        },
    );
    response
}

pub fn log_startup_notes(config: &GatewayConfig) {
    warn!(
        routes = config.routes.len(),
        pools = config.upstream_pools.len(),
        "gateway started with static configuration"
    );
}
