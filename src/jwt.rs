use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp,
};
use uuid::Uuid;

use serde::{Deserialize, Serialize};

pub const SESSION_SECONDS: u64 = 7200;

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub iat: u64,
    pub exp: u64,
    pub iss: String,
    pub jti: String,

    #[serde(default)]
    pub admin: bool,
}
pub struct JwtAuth {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    validation: Validation,
}

impl JwtAuth {
    pub fn new() -> Self {
        let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET missing");

        assert!(secret.len() >= 32, "JWT_SECRET is too short");

        let mut validation = Validation::new(Algorithm::HS256);

        validation.set_issuer(&["portfolio"]);

        validation.set_required_spec_claims(&["sub", "exp", "iss"]);

        validation.leeway = 0;

        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes())
                .expect("Invalid encoding key"),

            decoding_key: DecodingKey::from_secret(secret.as_bytes())
                .expect("Invalid decoding key"),

            validation,
        }
    }
    pub fn generate(
        &self,
        email: String,
        admin: bool,
    ) -> jsonwebtoken::errors::Result<(String, Claims)> {
        let now = get_current_timestamp();

        let claims = Claims {
            sub: email,
            iat: now,
            exp: now + SESSION_SECONDS,
            iss: "portfolio".to_string(),
            jti: Uuid::new_v4().to_string(),
            admin,
        };

        let token = encode(&Header::new(Algorithm::HS256), &claims, &self.encoding_key)?;

        Ok((token, claims))
    }

    pub fn validate(&self, token: &str) -> jsonwebtoken::errors::Result<Claims> {
        decode::<Claims>(token, &self.decoding_key, &self.validation).map(|data| data.claims)
    }
}
