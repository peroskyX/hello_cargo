use crate::{
    GatewayError, Result,
    auth::VerifiedClaims,
    cache::ProxiedResponse,
};
use axum::{
    body::{Body, to_bytes},
    http::{HeaderMap, HeaderName, HeaderValue, Request, Uri},
};
use reqwest::Client;
use std::net::IpAddr;

const HOP_BY_HOP_HEADERS: &[&str] = &[
    "connection",
    "keep-alive",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailers",
    "transfer-encoding",
    "upgrade",
];

pub async fn forward_request(
    client: &Client,
    backend: &str,
    client_ip: IpAddr,
    auth: Option<&VerifiedClaims>,
    request: Request<Body>,
) -> Result<ProxiedResponse> {
    let method = request.method().clone();
    let headers = request.headers().clone();
    let uri = request.uri().clone();
    let body = to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|error| GatewayError::upstream(error.to_string()))?;
    let url = build_upstream_url(backend, &uri);

    let mut upstream = client.request(method, url).body(body.clone());
    upstream = copy_request_headers(upstream, &headers);
    upstream = upstream.header("x-forwarded-for", client_ip.to_string());

    if let Some(claims) = auth {
        upstream = upstream.header("x-auth-sub", claims.sub.clone());
    }

    let response = upstream
        .send()
        .await
        .map_err(|error| GatewayError::upstream(error.to_string()))?;

    let status = response.status();
    let headers = filter_response_headers(response.headers());
    let body = response
        .bytes()
        .await
        .map_err(|error| GatewayError::upstream(error.to_string()))?;

    Ok(ProxiedResponse {
        status,
        headers,
        body,
    })
}

fn build_upstream_url(backend: &str, uri: &Uri) -> String {
    let path_and_query = uri.path_and_query().map(|value| value.as_str()).unwrap_or("/");
    format!("{}{}", backend.trim_end_matches('/'), path_and_query)
}

fn copy_request_headers(
    builder: reqwest::RequestBuilder,
    headers: &HeaderMap,
) -> reqwest::RequestBuilder {
    headers.iter().fold(builder, |builder, (name, value)| {
        if is_hop_by_hop(name.as_str()) || name.as_str().eq_ignore_ascii_case("host") {
            builder
        } else {
            builder.header(name, value)
        }
    })
}

fn filter_response_headers(headers: &HeaderMap) -> HeaderMap {
    let mut filtered = HeaderMap::new();

    for (name, value) in headers {
        if !is_hop_by_hop(name.as_str()) {
            filtered.append(name.clone(), value.clone());
        }
    }

    filtered
}

fn is_hop_by_hop(name: &str) -> bool {
    HOP_BY_HOP_HEADERS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(name))
}

#[allow(dead_code)]
fn _header(name: &'static str, value: &'static str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static(name),
        HeaderValue::from_static(value),
    )
}
