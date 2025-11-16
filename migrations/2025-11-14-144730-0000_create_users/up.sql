-- Your SQL goes here
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    email VARCHAR NOT NULL,
    password_hash VARCHAR NOT NULL,
    full_name VARCHAR,
    first_name VARCHAR,
    last_name VARCHAR,
    middle_name VARCHAR
)