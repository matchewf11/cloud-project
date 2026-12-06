use lambda_http::{Body, Request};
use rusqlite::Connection;
use std::fs;
use std::path::Path;
use storage_core::object_store::{LocalStore, ObjectStore};
use storage_core::storage_backend::{PostgreSql, Sqlite, StorageBackend};
use uuid::Uuid;

async fn transform_sample_csv() -> (LocalStore, Vec<u8>) {
    let csv_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/100_Sales_Records.csv");
    let raw_csv = fs::read(&csv_path).expect("failed to read sample CSV");

    let store = LocalStore::new();
    let req = Request::new(Body::Binary(raw_csv));
    let resp = transform_lambda::function_handler(&store, req)
        .await
        .expect("transform-lambda failed");
    assert_eq!(resp.status(), 200);

    let csv_key = match resp.body() {
        Body::Text(s) => s.trim().to_string(),
        other => panic!("expected text key from transform-lambda, got {other:?}"),
    };
    assert!(csv_key.starts_with("transformed/") && csv_key.ends_with(".csv"));

    let transformed_bytes = store.get(&csv_key).await.expect("missing transformed CSV");
    (store, transformed_bytes)
}

#[tokio::test]
async fn transform_and_load_sqlite_e2e() {
    let (store, transformed_bytes) = transform_sample_csv().await;

    let sqlite = Sqlite::new(store);
    let load_resp = sqlite.load(&transformed_bytes).await;

    let load_json = serde_json::to_value(&load_resp).expect("failed to serialize LoadResponse");
    let db_path = load_json["path"].as_str().expect("missing path field");
    assert!(db_path.starts_with("load/") && db_path.ends_with(".db"));

    let db_bytes = sqlite
        .client()
        .get(db_path)
        .await
        .expect("missing sqlite db");
    let tmp_db = format!("/tmp/test_verify_{}.db", Uuid::new_v4());
    fs::write(&tmp_db, &db_bytes).unwrap();

    let conn = Connection::open(&tmp_db).unwrap();

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM sales", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 100);

    let total_profit: f64 = conn
        .query_row("SELECT ROUND(SUM(total_profit), 2) FROM sales", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!((total_profit - 44_168_198.40).abs() < 0.01);

    let (gm_type, opt_type, units_type, profit_type): (String, String, String, String) = conn
        .query_row(
            "SELECT typeof(gross_margin), typeof(order_processing_time), typeof(units_sold), typeof(total_profit) FROM sales LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (
            gm_type.as_str(),
            opt_type.as_str(),
            units_type.as_str(),
            profit_type.as_str()
        ),
        ("real", "integer", "integer", "real")
    );

    let _ = fs::remove_file(&tmp_db);
}

#[tokio::test]
async fn transform_and_load_postgres_e2e() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        eprintln!("Skipping postgres E2E test: DATABASE_URL not set");
        return;
    };

    let (_, transformed_bytes) = transform_sample_csv().await;

    let pg = PostgreSql::connect(&database_url)
        .await
        .expect("failed to connect to postgres");

    // Load twice to verify table reuse and batch_id isolation
    let resp1 = pg.load(&transformed_bytes).await;
    let resp2 = pg.load(&transformed_bytes).await;

    let batch1 = serde_json::to_value(&resp1).unwrap()["path"]
        .as_str()
        .unwrap()
        .to_string();
    let batch2 = serde_json::to_value(&resp2).unwrap()["path"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(batch1, batch2);

    for batch in [&batch1, &batch2] {
        let (count, profit): (i64, f64) = sqlx::query_as(
            "SELECT COUNT(*), SUM(total_profit) FROM sales WHERE batch_id = $1::uuid",
        )
        .bind(batch)
        .fetch_one(pg.pool())
        .await
        .unwrap();

        assert_eq!(count, 100);
        assert!((profit - 44_168_198.40).abs() < 0.01);
    }

    // Clean up test batches so repeated runs stay tidy
    sqlx::query("DELETE FROM sales WHERE batch_id IN ($1::uuid, $2::uuid)")
        .bind(&batch1)
        .bind(&batch2)
        .execute(pg.pool())
        .await
        .unwrap();
}
