use jsonwebtoken::dangerous::insecure_decode_claims;
use jsonwebtoken::errors::Error;
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode,
    get_current_timestamp,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: u64,
    exp: u64,
}

fn main() {
    let secret: &[u8] = b"my-server-secret";
    let header: Header = Header::new(Algorithm::HS256);
    let encoding_key: EncodingKey = EncodingKey::from_secret(secret).unwrap();
    let decoding_key: DecodingKey = DecodingKey::from_secret(secret).unwrap();
    let validation: Validation = Validation::new(Algorithm::HS256);

    let now: u64 = get_current_timestamp();
    let claims: Claims = Claims {
        sub: 1,
        exp: now + 15 * 60,
    };
    let token: String = encode(&header, &claims, &encoding_key).unwrap();
    println!("token: {token}");

    let parts: Vec<&str> = token.split('.').collect();
    println!("parts: {}", parts.len());

    let peek: Claims = insecure_decode_claims(&token).unwrap();
    println!("1. read with no secret: {peek:?}");

    let right: Result<TokenData<Claims>, Error> = decode(&token, &decoding_key, &validation);
    println!("2. right secret: {:?}", right.map(|data| data.claims));

    let guess_key: DecodingKey = DecodingKey::from_secret(b"guess").unwrap();
    let wrong: Result<TokenData<Claims>, Error> = decode(&token, &guess_key, &validation);
    println!("3. wrong secret: {:?}", wrong.map(|data| data.claims));

    let attacker_key: EncodingKey = EncodingKey::from_secret(b"attacker").unwrap();
    let fake_claims: Claims = Claims {
        sub: 2,
        exp: claims.exp,
    };
    let fake: String = encode(&header, &fake_claims, &attacker_key).unwrap();
    let fake_parts: Vec<&str> = fake.split('.').collect();
    let tampered: String = format!("{}.{}.{}", fake_parts[0], fake_parts[1], parts[2]);
    let changed: Result<TokenData<Claims>, Error> = decode(&tampered, &decoding_key, &validation);
    println!("4. sub changed to 2: {:?}", changed.map(|data| data.claims));

    let old_claims: Claims = Claims {
        sub: 1,
        exp: now - 120,
    };
    let old: String = encode(&header, &old_claims, &encoding_key).unwrap();
    let expired: Result<TokenData<Claims>, Error> = decode(&old, &decoding_key, &validation);
    println!("5. expired: {:?}", expired.map(|data| data.claims));
}
