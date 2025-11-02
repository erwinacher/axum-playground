mod hello_world;
mod mirror_body_string;
mod mirror_body_json;
mod things;

use axum::{
    body::Body,
    routing::{get, post},
    Router
};
use hello_world::hello_world_handler;
use mirror_body_string::mirror_body_string_handler;
use mirror_body_json::mirror_body_json_handler;
use things::{things_handler, things_hard_coded_handler};

pub fn create_routes() -> Router<Body> {
    Router::new()
        .route("/", post(hello_world_handler))
        .route("/mirror_body_string", post(mirror_body_string_handler))
        .route("/mirror_body_json", post(mirror_body_json_handler))
        .route("/things/34", get(things_hard_coded_handler))
        .route("/things/:id", get(things_handler))

}
