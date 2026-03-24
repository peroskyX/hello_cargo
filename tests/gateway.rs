use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode},
    routing::get,
};
use hello_cargo::{
    auth::VerifiedClaims,
    config::{
        CacheConfig, GatewayConfig, JwtConfig, RateLimitConfig, RouteConfig, ServerConfig,
        UpstreamPoolConfig,
    },
    server::{self, AppState},
};
use jsonwebtoken::{EncodingKey, Header, encode};
use serde_json::{Value, json};
use std::{collections::HashMap, net::SocketAddr, sync::Arc};
use tokio::net::TcpListener;

#[tokio::test]
async fn proxies_requests_to_upstream() {
    let upstream_addr = spawn_upstream("blue", false).await;
    let gateway_addr = spawn_gateway(gateway_config(vec![upstream_addr], false, false, 50)).await;

    let response = reqwest::get(format!("http://{gateway_addr}/api/public/hello"))
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .json::<Value>()
            .await
            .expect("json")
            .get("upstream")
            .and_then(Value::as_str),
        Some("blue")
    );
}

#[tokio::test]
async fn requires_jwt_for_private_route() {
    let upstream_addr = spawn_upstream("secure", false).await;
    let gateway_addr = spawn_gateway(gateway_config(vec![upstream_addr], true, false, 50)).await;

    let response = reqwest::get(format!("http://{gateway_addr}/api/private/hello"))
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn rotates_requests_between_backends() {
    let upstream_a = spawn_upstream("a", false).await;
    let upstream_b = spawn_upstream("b", false).await;
    let gateway_addr =
        spawn_gateway(gateway_config(vec![upstream_a, upstream_b], false, false, 50)).await;

    let first = reqwest::get(format!("http://{gateway_addr}/api/public/demo"))
        .await
        .expect("first")
        .json::<Value>()
        .await
        .expect("json");
    let second = reqwest::get(format!("http://{gateway_addr}/api/public/demo"))
        .await
        .expect("second")
        .json::<Value>()
        .await
        .expect("json");

    assert_ne!(first["upstream"], second["upstream"]);
}

#[tokio::test]
async fn caches_successful_get_responses() {
    let upstream_addr = spawn_upstream("cached", true).await;
    let gateway_addr = spawn_gateway(gateway_config(vec![upstream_addr], false, true, 50)).await;

    let first = reqwest::get(format!("http://{gateway_addr}/api/public/cache"))
        .await
        .expect("first");
    let second = reqwest::get(format!("http://{gateway_addr}/api/public/cache"))
        .await
        .expect("second");

    assert_eq!(
        first
            .headers()
            .get("x-cache")
            .and_then(|value| value.to_str().ok()),
        Some("MISS")
    );
    assert_eq!(
        second
            .headers()
            .get("x-cache")
            .and_then(|value| value.to_str().ok()),
        Some("HIT")
    );
}

#[tokio::test]
async fn rate_limits_bursts_per_client_ip() {
    let upstream_addr = spawn_upstream("limited", false).await;
    let gateway_addr = spawn_gateway(gateway_config(vec![upstream_addr], false, false, 2)).await;
    let client = reqwest::Client::new();

    for _ in 0..2 {
        let response = client
            .get(format!("http://{gateway_addr}/api/public/rate"))
            .send()
            .await
            .expect("request");
        assert_eq!(response.status(), StatusCode::OK);
    }

    let third = client
        .get(format!("http://{gateway_addr}/api/public/rate"))
        .send()
        .await
        .expect("request");

    assert_eq!(third.status(), StatusCode::TOO_MANY_REQUESTS);
}

fn gateway_config(
    backends: Vec<SocketAddr>,
    auth_required: bool,
    cache_enabled: bool,
    max_requests: u64,
) -> GatewayConfig {
    GatewayConfig {
        server: ServerConfig {
            listen_addr: "127.0.0.1:0".into(),
            request_timeout_ms: 5_000,
        },
        jwt: Some(JwtConfig {
            enabled: true,
            secret: "secret".into(),
            issuer: Some("hello-gateway".into()),
            audience: Some("gateway-clients".into()),
        }),
        rate_limit: RateLimitConfig {
            enabled: true,
            max_requests,
            window_seconds: 60,
        },
        cache: CacheConfig {
            enabled: true,
            default_ttl_seconds: 60,
            max_entries: 32,
        },
        upstream_pools: HashMap::from([(
            "api".into(),
            UpstreamPoolConfig {
                backends: backends
                    .into_iter()
                    .map(|addr| format!("http://{addr}"))
                    .collect(),
            },
        )]),
        routes: vec![
            RouteConfig {
                name: "public".into(),
                path_prefix: "/api/public".into(),
                upstream_pool: "api".into(),
                auth_required: false,
                cache_enabled,
                allow_cache_for_authenticated: false,
                rate_limit_enabled: true,
                cache_ttl_seconds: Some(60),
            },
            RouteConfig {
                name: "private".into(),
                path_prefix: "/api/private".into(),
                upstream_pool: "api".into(),
                auth_required,
                cache_enabled: false,
                allow_cache_for_authenticated: false,
                rate_limit_enabled: true,
                cache_ttl_seconds: None,
            },
        ],
    }
}

async fn spawn_gateway(config: GatewayConfig) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let addr = listener.local_addr().expect("local addr");
    let state = Arc::new(AppState::from_config(config).expect("state"));

    tokio::spawn(async move {
        server::serve(listener, state).await.expect("server");
    });

    addr
}

async fn spawn_upstream(name: &'static str, counter: bool) -> SocketAddr {
    #[derive(Clone)]
    struct UpstreamState {
        name: &'static str,
        counter: bool,
        hits: Arc<tokio::sync::Mutex<u64>>,
    }

    async fn handler(
        State(state): State<UpstreamState>,
        headers: HeaderMap,
    ) -> (StatusCode, Json<Value>) {
        let mut hits = state.hits.lock().await;
        *hits += 1;

        let auth_sub = headers
            .get("x-auth-sub")
            .and_then(|value| value.to_str().ok())
            .map(|value| value.to_string());

        (
            StatusCode::OK,
            Json(json!({
                "upstream": state.name,
                "hits": if state.counter { *hits } else { 1 },
                "auth_sub": auth_sub,
            })),
        )
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let addr = listener.local_addr().expect("local addr");
    let state = UpstreamState {
        name,
        counter,
        hits: Arc::new(tokio::sync::Mutex::new(0)),
    };
    let app = Router::new()
        .route("/*path", get(handler))
        .with_state(state);

    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("upstream");
    });

    addr
}

#[allow(dead_code)]
fn jwt_header() -> HeaderMap {
    let mut headers = HeaderMap::new();
    let token = encode(
        &Header::default(),
        &VerifiedClaims {
            sub: "demo-user".into(),
            exp: 4_102_444_800,
            iss: Some("hello-gateway".into()),
            aud: Some("gateway-clients".into()),
        },
        &EncodingKey::from_secret("secret".as_bytes()),
    )
    .expect("token");
    headers.insert(
        "authorization",
        HeaderValue::from_str(&format!("Bearer {token}")).expect("header"),
    );
    headers
}
