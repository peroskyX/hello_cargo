use crate::{
    GatewayError, Result,
    config::JwtConfig,
};
use axum::http::header::AUTHORIZATION;
use axum::http::{HeaderMap, HeaderValue};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedClaims {
    pub sub: String,
    pub exp: usize,
    pub iss: Option<String>,
    pub aud: Option<String>,
}

#[derive(Clone)]
pub struct JwtAuthenticator {
    decoding_key: DecodingKey,
    validation: Validation,
}

impl JwtAuthenticator {
    pub fn from_config(config: &JwtConfig) -> Self {
        let mut validation = Validation::new(Algorithm::HS256);

        if let Some(issuer) = &config.issuer {
            validation.set_issuer(&[issuer.as_str()]);
        }

        if let Some(audience) = &config.audience {
            validation.set_audience(&[audience.as_str()]);
        }

        Self {
            decoding_key: DecodingKey::from_secret(config.secret.as_bytes()),
            validation,
        }
    }

    pub fn authenticate_headers(&self, headers: &HeaderMap) -> Result<VerifiedClaims> {
        let value = headers
            .get(AUTHORIZATION)
            .ok_or_else(|| GatewayError::unauthorized("missing Authorization header"))?;
        self.authenticate_header_value(value)
    }

    pub fn authenticate_header_value(&self, value: &HeaderValue) -> Result<VerifiedClaims> {
        let bearer = value
            .to_str()
            .map_err(|_| GatewayError::unauthorized("authorization header is not valid UTF-8"))?;
        let token = bearer
            .strip_prefix("Bearer ")
            .ok_or_else(|| GatewayError::unauthorized("authorization header must use Bearer"))?;

        let token_data = decode::<VerifiedClaims>(token, &self.decoding_key, &self.validation)
            .map_err(|error| GatewayError::unauthorized(error.to_string()))?;

        Ok(token_data.claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{EncodingKey, Header, encode};

    fn token(sub: &str) -> String {
        encode(
            &Header::default(),
            &VerifiedClaims {
                sub: sub.into(),
                exp: 4_102_444_800,
                iss: None,
                aud: None,
            },
            &EncodingKey::from_secret("secret".as_bytes()),
        )
        .expect("token")
    }

    #[test]
    fn validates_well_formed_bearer_token() {
        let auth = JwtAuthenticator::from_config(&JwtConfig {
            enabled: true,
            secret: "secret".into(),
            issuer: None,
            audience: None,
        });
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", token("alice"))).expect("header"),
        );

        let claims = auth.authenticate_headers(&headers).expect("claims");

        assert_eq!(claims.sub, "alice");
    }

    #[test]
    fn rejects_invalid_token() {
        let auth = JwtAuthenticator::from_config(&JwtConfig {
            enabled: true,
            secret: "secret".into(),
            issuer: None,
            audience: None,
        });
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, HeaderValue::from_static("Bearer not-a-jwt"));

        let error = auth.authenticate_headers(&headers).expect_err("should fail");

        assert!(error.to_string().contains("authentication failed"));
    }
}
