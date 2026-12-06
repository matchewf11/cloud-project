use reqwest::Client;
use serde_json::json;
use std::{env, error::Error};

static CSV: &str = include_str!("../../data/100_Sales_Records.csv");

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;

    let client = Client::new();

    // Do transform thing!!!
    let transform_url = env::var("TRANSFORM")?;
    let response = client
        .post(transform_url)
        .header("Content-Type", "text/csv")
        .body(CSV)
        .send()
        .await?;
    let csv_path = response.text().await?;
    println!("TRANSFORM: {csv_path}");

    // Load Parquet!!!
    let load_parquet_url = env::var("LOAD_PARQUET")?;
    let response = client
        .post(load_parquet_url)
        .json(&json!({ "path": csv_path }))
        .send()
        .await?;
    let load_parquet_resp = response.text().await?;
    println!("LOAD_PARQUET: {load_parquet_resp}");

    // Load Sqlite!!!
    let load_sqlite_url = env::var("LOAD_SQLITE")?;
    let response = client
        .post(load_sqlite_url)
        .json(&json!({ "path": csv_path }))
        .send()
        .await?;
    let load_sqlite_resp = response.text().await?;
    println!("LOAD_SQLITE: {load_sqlite_resp}");


    Ok(())
}
