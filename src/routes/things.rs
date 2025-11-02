// working with pat variables
use axum::extract::Path;

pub async fn things_handler(Path(id): Path<i32>) -> String {
    id.to_string()
}

pub async fn things_hard_coded_handler() -> String {
    "you got 15".to_string()
}
