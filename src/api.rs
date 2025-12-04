use crate::{
  base::{Error, Result},
  db::Pool,
};
use actix_web::{get, HttpResponse, Responder};

struct Foo {
  bar: i64,
}

#[get("/hello")]
pub async fn hello(pool: Pool) -> Result<impl Responder> {
  let conn = pool.get()?;
  let mut stmt = conn.prepare("SELECT bar FROM foo;")?;
  let mut iter = stmt.query_map([], |row| Ok(Foo { bar: row.get(0)? }))?;
  let foo = iter.next().ok_or(Error::NoRecords)?;

  Ok(HttpResponse::Ok().body(format!("{}", foo?.bar)))
}
