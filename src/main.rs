mod api;
mod auth;
mod base;
mod db;
#[cfg(not(debug_assertions))]
mod tls;

use actix_web::{
  get, web, App, HttpRequest, HttpResponse, HttpServer, Responder,
};
use actix_web_httpauth::middleware::HttpAuthentication;
use auth::authenticate;
use base::{Error, Result};
use db::Pool;
use lazy_static::lazy_static;
use r2d2_sqlite::SqliteConnectionManager;
use static_files::Resource;
use std::{collections::HashMap, time::Duration};

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

lazy_static! {
  static ref RESOURCES: HashMap<&'static str, Resource> = generate();
}

#[get("/")]
async fn home(pool: Pool) -> Result<impl Responder> {
  let mut conn = pool.get()?;
  let tx = conn.transaction()?;
  tx.execute("UPDATE foo SET bar = bar + 1", [])?;
  tx.commit()?;

  Ok(
    HttpResponse::Ok()
      .content_type("text/html")
      .body(RESOURCES.get("index.html").ok_or(Error::Resource)?.data),
  )
}

#[get("/{filename:.*}")]
async fn index(req: HttpRequest) -> Result<impl Responder> {
  let filename = req.match_info().query("filename");
  let resource = RESOURCES
    .get(filename)
    .ok_or(Error::NotFound(String::from(filename)))?;

  Ok(
    HttpResponse::Ok()
      .append_header(("Cache-Control", "max-age=604800"))
      .content_type(resource.mime_type)
      .body(resource.data),
  )
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
  let manager = SqliteConnectionManager::file("app.db");

  let pool = web::Data::new(
    r2d2::Pool::builder()
      .max_size(15)
      .connection_timeout(Duration::from_secs(30))
      .build(manager)
      .unwrap(),
  );

  db::init(pool.clone());

  let server = HttpServer::new(move || {
    let auth = HttpAuthentication::bearer(|req, credentials| async {
      if let Ok(_claims) = authenticate(credentials) {
        return Ok(req);
      }
      Ok(req)
    });
    App::new()
      .app_data(pool.clone())
      .service(web::scope("/api").wrap(auth).service(api::hello))
      .service(auth::login)
      .service(home)
      .service(index)
  });

  #[cfg(debug_assertions)]
  let app = server.bind(("127.0.0.1", 8080))?;

  #[cfg(not(debug_assertions))]
  let app = server
    .bind_rustls_0_23(tls::get_addr().as_str(), tls::get_config().unwrap())?;

  app.run().await
}
