mod db;
mod routes;
mod scheduler;

use actix_web::{App, HttpServer, web};
use std::io;

#[actix_web::main]
async fn main() -> io::Result<()> {
    let pool = db::create_connection_pool();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/users", web::get().to(routes::users::list_users))
            .route("/users", web::post().to(routes::users::create_user))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
