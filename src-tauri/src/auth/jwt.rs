use anyhow::Result;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,        // user_id
    pub username: String,
    pub exp: i64,        // Expiration (Unix timestamp)
    pub iat: i64,        // Issued at (Unix timestamp)
}

/// Generate a JWT token for a user
pub fn generate_token(user_id: i64, username: &str) -> Result<String> {
    let jwt_secret = env::var("JWT_SECRET")
        .map_err(|_| anyhow::anyhow!("JWT_SECRET must be set in environment"))?;

    let expiry_hours: i64 = env::var("JWT_EXPIRY_HOURS")
        .unwrap_or_else(|_| "24".to_string())
        .parse()
        .unwrap_or(24);

    let now = Utc::now();
    let expiration = now + Duration::hours(expiry_hours);

    let claims = Claims {
        sub: user_id,
        username: username.to_string(),
        exp: expiration.timestamp(),
        iat: now.timestamp(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )?;

    Ok(token)
}

/// Validate a JWT token and extract claims
pub fn validate_token(token: &str) -> Result<Claims> {
    let jwt_secret = env::var("JWT_SECRET")
        .map_err(|_| anyhow::anyhow!("JWT_SECRET must be set in environment"))?;

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(token_data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_validate_token() {
        // Set test environment variables
        env::set_var("JWT_SECRET", "test-secret-key-for-testing-purposes");
        env::set_var("JWT_EXPIRY_HOURS", "1");

        let token = generate_token(123, "testuser").expect("Failed to generate token");
        let claims = validate_token(&token).expect("Failed to validate token");

        assert_eq!(claims.sub, 123);
        assert_eq!(claims.username, "testuser");
    }

    #[test]
    fn test_invalid_token() {
        env::set_var("JWT_SECRET", "test-secret-key-for-testing-purposes");

        let result = validate_token("invalid.token.here");
        assert!(result.is_err());
    }
}
