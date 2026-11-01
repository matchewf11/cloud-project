use super::*;
use lambda_http::Request;

static CSV: &[u8] = include_bytes!("../../../data/100_Sales_Records.csv");

#[tokio::test]
async fn test_unique_order_id() {
    let request = Request::new(CSV.into());
    let _response = function_handler(request).await.unwrap();

    todo!("Acutally test this");
}

/*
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
*/

/*
1. Add column [Order Processing Time] column that stores an integer value representing the
number of days between the [Order Date] and [Ship Date]
2. Transform [Order Priority] column:
L to “Low”
M to “Medium”
H to “High”
C to “Critical”
3. Add a [Gross Margin] column. The Gross Margin Column is a percentage calculated using the
formula: [Total Profit] / [Total Revenue]. It is stored as a floating point value (e.g 0.25 for 25%
profit).
4. Remove duplicate data identified by [Order ID]. Any record having an a duplicate [Order ID] that
has already been processed will be ignored.

// dont forget to write ot s3
*/
