use actix_web::web;
use include_dir::{include_dir, Dir};
use lazy_static::lazy_static;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite_migration::Migrations;

pub type Pool = web::Data<r2d2::Pool<SqliteConnectionManager>>;

static MIGRATIONS_DIR: Dir = include_dir!("./migrations");

lazy_static! {
  static ref MIGRATIONS: Migrations<'static> =
    Migrations::from_directory(&MIGRATIONS_DIR).unwrap();
}

pub fn init(pool: Pool) {
  let mut conn = pool.get().unwrap();

  conn
    .pragma_update_and_check(None, "journal_mode", &"WAL", |_| Ok(()))
    .unwrap();

  conn.pragma_update(None, "synchronous", &"normal").unwrap();
  conn.pragma_update(None, "foreign_keys", &"on").unwrap();

  MIGRATIONS.to_latest(&mut conn).unwrap();
}
