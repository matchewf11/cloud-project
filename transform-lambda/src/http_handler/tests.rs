use super::*;
use lambda_http::Request;
use std::str;
use storage_core::LocalStore;
use tokio::fs;

static CSV: &[u8] = include_bytes!("../../../data/100_Sales_Records.csv");

#[tokio::test]
async fn test_unique_order_id() {
    let client = LocalStore;
    let request = Request::new(CSV.into());
    let response = function_handler(&client, request).await.unwrap();

    assert_eq!(response.status(), 200);

    let file_name = str::from_utf8(response.body()).unwrap();
    let body = client.get(&file_name).await.unwrap();

    let reader = csv::Reader::from_reader(body.as_slice());
    let mut set = HashSet::new();
    for result in reader.into_deserialize() {
        let record: UpdatedRow = result.unwrap();
        assert!(set.insert(record.order_id));
    }

    fs::remove_dir_all(LocalStore::bucket()).await.unwrap();
}
