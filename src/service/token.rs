use std::collections::HashMap;
use std::env;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use tracing::info;

pub trait TokenService {
    fn generate_token(&self, claims: &HashMap<String, String>) -> Result<String, String>;
    fn verify_token(&self, token: &str) -> Result<HashMap<String, String>, String>;
}

pub struct JwtTokenService {}

const JWT_SECRET: &str = "JWT_SECRET";

impl TokenService for JwtTokenService {
    fn generate_token(&self, claims_map: &HashMap<String, String>) -> Result<String, String> {
        let jwt_secret = env::var(JWT_SECRET).unwrap_or_else(|_| "NotFound".to_string());

        // JWTs usually require an 'exp' (expiration) field to be secure
        let mut claims = claims_map.clone();

        // Optional: Add an expiration if not present (e.g., 24 hours from now)
        if !claims.contains_key("exp") {
            let exp = (Utc::now() + Duration::hours(24)).timestamp();
            claims.insert("exp".to_string(), exp.to_string());
        }

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(jwt_secret.as_ref()),
        ).map_err(|e| format!("Token generation failed: {}", e))
    }

    fn verify_token(&self, token: &str) -> Result<HashMap<String, String>, String> {
        let jwt_secret = env::var(JWT_SECRET).unwrap_or_else(|_| "NotFound".to_string());
        let mut validation = Validation::new(Algorithm::HS256);

        validation.validate_exp = false;

        // In a real app, you might want to validate specific fields
        validation.set_required_spec_claims(&["sub"]);

        info!("Validating token: {}", token);

        let token_data = decode::<HashMap<String, String>>(
            token,
            &DecodingKey::from_secret(jwt_secret.as_ref()),
            &validation,
        ).map_err(|e| format!("Token verification failed: {}", e))?;

        Ok(token_data.claims)
    }
}