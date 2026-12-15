use aws_config::BehaviorVersion;
use aws_sdk_s3::Client;
use http_handler::{Backend, function_handler};
use lambda_http::{Error, run, service_fn, tracing};
use std::env;
use storage_core::storage_backend::{Parquet, PostgreSql, Sqlite};

mod http_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let client = Client::new(&config);
    let backend = env::var("STORAGE_BACKEND").expect("Storage Backend Env Var not present");

    let backend = match backend.as_str() {
        "parquet" => Backend::Parquet(Parquet::new(client.clone())),
        "sqlite" => Backend::Sqlite(Sqlite::new(client.clone())),
        "aurora" => {
            let database_url = env::var("DATABASE_URL").expect("DATABASE_URL Env Var not present");
            let pg = PostgreSql::connect(&database_url)
                .await
                .expect("Failed to connect to Aurora PostgreSQL");
            Backend::PostgreSql(pg)
        }
        s => panic!("Env var does not match: {s}"),
    };

    run(service_fn(|r| function_handler(&client, &backend, r))).await
}
