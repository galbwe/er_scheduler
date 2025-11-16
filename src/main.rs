mod db;
mod routes;

use actix_web::{App, HttpServer, web};
use bcrypt::{BcryptError, BcryptResult, DEFAULT_COST, hash, verify};
use diesel::prelude::*;
use std::io;

#[actix_web::main]
async fn main() -> io::Result<()> {
    let pool = db::create_connection_pool();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/users", web::get().to(routes::users::list_users))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await

    // match db::list_users(connection) {
    //     Ok(users) => println!("{} users before: {:?}", users.len(), users),
    //     Err(e) => println!("{}", e.to_string()),
    // }

    // match db::create_user(connection, "test_user_44@gmail.com", "verycertainsupersafe") {
    //     Ok(user) => println!("Created user: {:?}", user),
    //     Err(e) => println!("{}", e.to_string()),
    // }

    // match db::list_users(connection) {
    //     Ok(users) => println!("{} users after {:?}", users.len(), users),
    //     Err(e) => println!("{}", e.to_string()),
    // }
}
