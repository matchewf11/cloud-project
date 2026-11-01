use aws_config::BehaviorVersion;
use aws_sdk_s3::Client;
use http_handler::function_handler;
use lambda_http::{Error, run, service_fn, tracing};

mod http_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let client = Client::new(&config);
    run(service_fn(|r| function_handler(&client, r))).await
}
