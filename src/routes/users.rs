use crate::db;

use actix_web::{HttpResponse, Responder, error, get, post, web};
use diesel::PgConnection;

// TODO: define DbPool type

pub async fn list_users(pool: web::Data<db::DbPool>) -> actix_web::Result<impl Responder> {
    let users = web::block(move || {
        let mut conn = pool
            .get()
            .expect("Couldn't get a connection to the db pool");
        db::list_users(&mut conn)
    })
    .await
    .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(users))
}
