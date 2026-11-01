use super::*;
use lambda_http::Request;

static CSV: &[u8] = include_bytes!("../../../data/100_Sales_Records.csv");

#[tokio::test]
async fn test_http_handler() {
    let request = Request::new(CSV.into());
    let response = function_handler(request).await.unwrap();

    assert_eq!(response.status(), 200);
    let body_bytes = response.body().to_vec();
    let body_string = String::from_utf8(body_bytes).unwrap();
    assert_eq!(
        body_string,
        "Hello world, this is an AWS Lambda HTTP request"
    );
}
