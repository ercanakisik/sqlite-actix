use crate::base::Result;
use actix_web::{get, HttpResponse, Responder};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use jsonwebtoken::{
  decode, encode, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
  exp: usize,
}

pub fn authenticate(credentials: BearerAuth) -> Result<Claims> {
  let token = decode::<Claims>(
    &credentials.token(),
    &DecodingKey::from_secret("secret".as_ref()),
    &Validation::default(),
  )?;
  Ok(token.claims)
}

#[get("/login")]
pub async fn login() -> Result<impl Responder> {
  let claims = Claims { exp: 0 };

  let token = encode(
    &Header::default(),
    &claims,
    &EncodingKey::from_secret("secret".as_ref()),
  )
  .unwrap();

  Ok(HttpResponse::Ok().body(token))
}
