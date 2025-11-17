use crate::db::{self, models::NewUser};

use actix_web::{HttpResponse, Responder, error, web};
use serde::Deserialize;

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

#[derive(Deserialize)]
pub struct CreateUserBody {
    email: String,
    password: String,
}

pub async fn create_user(
    pool: web::Data<db::DbPool>,
    new_user: web::Json<CreateUserBody>,
) -> actix_web::Result<impl Responder> {
    let email = new_user.email.clone();
    let password = new_user.password.clone();

    let user = web::block(move || {
        let mut conn = pool
            .get()
            .expect("Couldn't get a connection to the db pool");

        db::create_user(&mut conn, email.as_str(), password.as_str())
    })
    .await
    .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(user))
}
