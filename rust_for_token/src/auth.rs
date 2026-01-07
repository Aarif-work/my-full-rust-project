use crate::models::Claims;
use chrono::{Utc, Duration};
use jsonwebtoken::{encode, Header, EncodingKey};

// Generate JWT token
pub fn generate_jwt(username: &str, role: &str, secret: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let exp = (Utc::now() + Duration::hours(24)).timestamp() as usize;
    let claims = Claims {
        sub: username.to_owned(),
        role: role.to_owned(),
        exp,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
}
