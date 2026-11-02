use super::*;
use lambda_http::Request;
use std::str;
use storage_core::LocalStore;

static CSV: &[u8] = include_bytes!("../../../data/100_Sales_Records.csv");

struct Harness {
    body: Vec<u8>,
    // Held so tempdir does not drop
    _client: LocalStore,
}

impl Harness {
    async fn new() -> Self {
        let client = LocalStore::new();
        let response = function_handler(&client, Request::new(CSV.into()))
            .await
            .unwrap();

        assert_eq!(response.status(), 200);

        let file_name = str::from_utf8(response.body()).unwrap();
        let body = client.get(file_name).await.unwrap();

        Self {
            _client: client,
            body: body,
        }
    }

    fn records(&self) -> impl Iterator<Item = UpdatedRow> {
        csv::Reader::from_reader(self.body.as_slice())
            .into_deserialize()
            .map(|res| res.unwrap())
    }
}

#[tokio::test]
async fn test_unique_order_id() {
    let harness = Harness::new().await;
    assert_eq!(
        harness.records().count(),
        harness
            .records()
            .map(|r| r.order_id)
            .collect::<HashSet<_>>()
            .len(),
    );
}

#[tokio::test]
async fn test_order_processing_time() {
    // Assert that this field is ABS([Order Date] - [Ship Date])
    todo!();
}

#[tokio::test]
async fn test_gross_margin() {
    // Assert [Gross Marigin] = [Total Profit] / [Total Revenue]
    todo!();
}

#[tokio::test]
async fn test_order_priority() {
    // Assert raw storage stores "Low" instead of L
    // - Low L
    // - Medium M
    // - High H
    // - Critial C
    todo!();
}
