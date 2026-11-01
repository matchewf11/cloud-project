use super::*;
use lambda_http::Request;

static CSV: &[u8] = include_bytes!("../../../data/100_Sales_Records.csv");

#[tokio::test]
async fn test_unique_order_id() {
    /*
    let request = Request::new(CSV.into());
    let response = function_handler(request).await.unwrap();

    assert_eq!(response.status(), 200);

    let body = response.body().to_vec();
    let reader = csv::Reader::from_reader(body.as_slice());

    let mut set = HashSet::new();
    for result in reader.into_deserialize() {
        let record: UpdatedRow = result.unwrap();
        assert!(set.insert(record.order_id));
    }
    */
    todo!();
}
