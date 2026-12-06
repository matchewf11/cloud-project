use lambda_http::{Body, Request};
use rusqlite::Connection;
use std::fs;
use std::path::Path;
use storage_core::object_store::{LocalStore, ObjectStore};
use storage_core::storage_backend::{Sqlite, StorageBackend};
use uuid::Uuid;

#[tokio::test]
async fn transform_and_load_sqlite_e2e() {
    let csv_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/100_Sales_Records.csv");
    let raw_csv = fs::read(&csv_path).expect("failed to read sample CSV");

    let store = LocalStore::new();

    // 1. Run transform-lambda handler against LocalStore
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

    // 2. Fetch transformed CSV and feed it into Sqlite::load
    let transformed_bytes = store.get(&csv_key).await.expect("missing transformed CSV");
    let sqlite = Sqlite::new(store);
    let load_resp = sqlite.load(&transformed_bytes).await;

    let load_json = serde_json::to_value(&load_resp).expect("failed to serialize LoadResponse");
    let db_path = load_json["path"].as_str().expect("missing path field");
    assert!(db_path.starts_with("load/") && db_path.ends_with(".db"));

    // 3. Pull the generated .db back out and verify contents with rusqlite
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
