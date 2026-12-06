use reqwest::Client;
use std::{env, error::Error};

static CSV: &str = include_str!("../../data/100_Sales_Records.csv");

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;
    let transform_url = env::var("TRANSFORM")?;
    let client = Client::new();
    let response = client
        .post(transform_url)
        .header("Content-Type", "text/csv")
        .body(CSV)
        .send()
        .await?;
    let csv_path = response.text().await?;

    println!("{csv_path}");

    Ok(())
}
