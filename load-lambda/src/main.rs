use aws_config::BehaviorVersion;
use aws_sdk_s3::Client;
use http_handler::function_handler;
use lambda_http::{Error, run, service_fn, tracing};
use storage_core::storage_backend::Parquet;

mod http_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let client = Client::new(&config);
    let backend: Parquet = todo!("Actually set up a system to choose the backend");
    run(service_fn(|r| function_handler(&client, &backend, r))).await
}
