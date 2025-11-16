pub mod models;
pub mod schema;

use diesel::prelude::*;
use dotenvy::dotenv;
use std::env;

use bcrypt::{BcryptError, BcryptResult, DEFAULT_COST, hash, verify};
use diesel::r2d2;

pub type DbPool = r2d2::Pool<r2d2::ConnectionManager<PgConnection>>;

pub fn create_connection() -> PgConnection {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

pub fn create_connection_pool() -> r2d2::Pool<r2d2::ConnectionManager<PgConnection>> {
    // TODO; make host and port function arguments
    let manager = r2d2::ConnectionManager::<PgConnection>::new(
        "postgresql://er-scheduler:er-scheduler@localhost:5432/er_scheduler",
    );
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Could not connect to provided postgres database");
    return pool;
}

pub fn create_user(
    conn: &mut PgConnection,
    email: &str,
    password: &str,
) -> Result<models::User, String> {
    use crate::db::schema::users;

    // hash the password
    let pwd_hash = hash(password, DEFAULT_COST);
    if let Err(e) = pwd_hash {
        return Err(format!("Error hashing password: {}", e.to_string()));
    }

    let pwd_hash_string = pwd_hash.unwrap();
    let new_user = models::NewUser {
        email,
        password_hash: &pwd_hash_string.as_str(),
    };
    let res = diesel::insert_into(users::table)
        .values(&new_user)
        .returning(models::User::as_returning())
        .get_result(conn);
    match res {
        Ok(user) => Ok(user),
        Err(e) => Err(format!("Error inserting user into db: {}", e)),
    }
}

pub fn list_users(conn: &mut PgConnection) -> Vec<models::User> {
    use crate::db::schema::users::dsl::*;

    return users
        .select(models::User::as_select())
        .load(conn)
        .expect("Error loading users");
}
