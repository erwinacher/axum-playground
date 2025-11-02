
use axum::{extract::Json, response::Json as JsonResponse };
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Input {
    message: String
}

#[derive(Serialize)]
pub struct Output {
    reply: String,
    load: String,
}

pub async fn mirror_body_json_handler(Json(input): Json<Input>) -> JsonResponse<Output> {
    Json(Output {
        reply: format!("{}: hababa", input.message.trim()),
        load: format!("{}:", "Hello from axum"),
    })
}
