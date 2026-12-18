use reqwest::Client;
use serde_json::{Value, json};
use std::{env, error::Error, time::Instant};

static CSV: &str = include_str!("../../data/10000_Sales_Records.csv");

async fn transform(client: &Client) -> Result<String, Box<dyn Error>> {
    let transform_url = env::var("TRANSFORM")?;
    let response = client
        .post(transform_url)
        .header("Content-Type", "text/csv")
        .body(CSV)
        .send()
        .await?;
    let csv_path = response.text().await?;
    println!("TRANSFORM: {csv_path}");
    Ok(csv_path)
}

async fn load_parquet(client: &Client, csv_path: String) -> Result<String, Box<dyn Error>> {
    let load_parquet_url = env::var("LOAD_PARQUET")?;
    let response = client
        .post(load_parquet_url)
        .json(&json!({ "path": csv_path }))
        .send()
        .await?;
    let load_parquet_resp: Value = response.json().await?;
    println!("LOAD_PARQUET: {load_parquet_resp}");

    let path = load_parquet_resp["path"]
        .as_str()
        .ok_or("Missing path in response")?
        .to_owned();

    Ok(path)
}

async fn load_sqlite(client: &Client, csv_path: String) -> Result<String, Box<dyn Error>> {
    let load_sqlite_url = env::var("LOAD_SQLITE")?;
    let response = client
        .post(load_sqlite_url)
        .json(&json!({ "path": csv_path }))
        .send()
        .await?;
    let load_sqlite_resp: Value = response.json().await?;

    println!("LOAD_SQLITE: {load_sqlite_resp}");

    let path = load_sqlite_resp["path"]
        .as_str()
        .ok_or("Missing path in response")?
        .to_owned();

    Ok(path)
}

async fn load_aurora(client: &Client, csv_path: String) -> Result<String, Box<dyn Error>> {
    let load_aurora_url = env::var("LOAD_AURORA")?;
    let response = client
        .post(load_aurora_url)
        .json(&json!({ "path": csv_path }))
        .send()
        .await?;
    let load_aurora_resp: Value = response.json().await?;
    println!("LOAD_AURORA: {load_aurora_resp}");

    let path = load_aurora_resp["path"]
        .as_str()
        .ok_or("Missing path in response")?
        .to_owned();

    Ok(path)
}

async fn query_aurora(client: &Client, path: String) -> Result<(), Box<dyn Error>> {
    let query_aurora_url = env::var("QUERY_AURORA").unwrap();
    let response = client
        .post(query_aurora_url)
        .json(&json!({
            "path": path,
            "items": [{
                "col": "unit_cost",
                "aggr": "avg",
            }]
        }))
        .send()
        .await?;
    let query_aurora_resp = response.text().await?;
    println!("QUERY_AUROA: {query_aurora_resp}");
    Ok(())
}

async fn query_parquet(client: &Client, path: String) -> Result<(), Box<dyn Error>> {
    let query_parquet_url = env::var("QUERY_PARQUET").unwrap();
    let response = client
        .post(query_parquet_url)
        .json(&json!({ "path": path, "items": [{
                "col": "Unit Cost",
                "aggr": "avg",
            }] }))
        .send()
        .await?;
    let query_parquet_resp = response.text().await?;
    println!("QUERY_PARQUET: {query_parquet_resp}");
    Ok(())
}

async fn query_sqlite(client: &Client, path: String) -> Result<(), Box<dyn Error>> {
    let query_sqlite_url = env::var("QUERY_SQLITE").unwrap();
    let response = client
        .post(query_sqlite_url)
        .json(&json!({ "path": path, "items": [{
            "col": "unit_cost",
            "aggr": "avg",
        }] }))
        .send()
        .await?;
    let query_sqlite_resp = response.text().await?;
    println!("QUERY_SQLITE: {query_sqlite_resp}");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv()?;

    let client = Client::new();

    println!("AURORA=============================================================");
    {
        let mut tasks = tokio::task::JoinSet::new();
        for i in 0..5 {
            let client = client.clone();
            tasks.spawn(async move {
                let start = Instant::now();
                let csv_path = transform(&client).await.unwrap();
                let load = load_aurora(&client, csv_path).await.unwrap();
                let _ = query_aurora(&client, load).await.unwrap();
                println!("{}", start.elapsed().as_millis());
            });
        }
        while let Some(result) = tasks.join_next().await {
            result?;
        }
    }

    println!("SQLITE=============================================================");
    {
        let mut tasks = tokio::task::JoinSet::new();
        for i in 0..5 {
            let client = client.clone();
            tasks.spawn(async move {
                let start = Instant::now();
                let csv_path = transform(&client).await.unwrap();
                let load = load_sqlite(&client, csv_path).await.unwrap();
                let _ = query_sqlite(&client, load).await.unwrap();
                println!("{}", start.elapsed().as_millis());
            });
        }
        while let Some(result) = tasks.join_next().await {
            result?;
        }
    }

    println!("PARQUET=============================================================");
    {
        let mut tasks = tokio::task::JoinSet::new();
        for i in 0..5 {
            let client = client.clone();
            tasks.spawn(async move {
                let start = Instant::now();
                let csv_path = transform(&client).await.unwrap();
                let load = load_parquet(&client, csv_path).await.unwrap();
                let _ = query_parquet(&client, load).await.unwrap();
                println!("{}", start.elapsed().as_millis());
            });
        }
        while let Some(result) = tasks.join_next().await {
            result?;
        }
    }

    Ok(())
}
