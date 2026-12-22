use jsonwebtoken::{
    encode,
    decode,
    Algorithm,
    EncodingKey,
    DecodingKey,
    Header,
    Validation,
    get_current_timestamp,
};

use serde::{Serialize, Deserialize};

pub const SESSION_SECONDS: u64 = 7200;

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub iat: u64,
    pub exp: u64,
    pub iss: String,
}
pub struct JwtAuth {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    validation: Validation,
}

impl JwtAuth {
    pub fn new() -> Self {

        let secret = std::env::var("JWT_SECRET")
            .expect("JWT_SECRET missing");

        assert!(
            secret.len() >= 32,
            "JWT_SECRET is too short"
        );

        let mut validation = Validation::new(Algorithm::HS256);

        validation.set_issuer(&["portfolio"]);

        validation.set_required_spec_claims(
            &["sub", "exp", "iss"]
        );

        validation.leeway = 0;

        Self {
            encoding_key: EncodingKey::from_secret(
                secret.as_bytes()
            ).expect("Invalid encoding key"),

            decoding_key: DecodingKey::from_secret(
                secret.as_bytes()
            ).expect("Invalid decoding key"),

            validation,
        }
    }
}