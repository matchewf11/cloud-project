use aws_config::BehaviorVersion;
use aws_sdk_s3::Client;
use http_handler::function_handler;
use lambda_http::{Error, run, service_fn, tracing};
use storage_core::storage_backend::Parquet;
use std::env;

mod http_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let client = Client::new(&config);
    let backend = env::var("STORAGE_BACKEND").expect("Storage Backend Env Var not present");

    let backend: Box<dyn StorageBackend> = match backend.as_str() {
        "parquet" => Box::new(Parquet::new(client.clone())),
        "sqlite" => Box::new(Sqlite::new(client.clone())),
        s => panic!("Env var does not match: {s}"),
    };

    run(service_fn(|r| function_handler(&client, backend, r))).await
}
