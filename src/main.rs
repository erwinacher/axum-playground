use hello_world::run;

#[tokio::main]
async fn main() {
    // build our application with a single route
    //let app = Router::new()
    //    .route("/", get(|| async { "Hello, World!" }));
    run().await
}
