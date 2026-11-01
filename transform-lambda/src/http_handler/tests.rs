
/*
use super::*;
use lambda_http::{Request, RequestExt};
use std::collections::HashMap;

#[tokio::test]
async fn test_generic_http_handler() {
    let request = Request::default();

    let response = function_handler(request).await.unwrap();
    assert_eq!(response.status(), 200);

    let body_bytes = response.body().to_vec();
    let body_string = String::from_utf8(body_bytes).unwrap();

    assert_eq!(
        body_string,
        "Hello world, this is an AWS Lambda HTTP request"
    );
}

#[tokio::test]
async fn test_http_handler_with_query_string() {
    let mut query_string_parameters: HashMap<String, String> = HashMap::new();
    query_string_parameters.insert("name".into(), "transform-lambda".into());

    let request = Request::default().with_query_string_parameters(query_string_parameters);

    let response = function_handler(request).await.unwrap();
    assert_eq!(response.status(), 200);

    let body_bytes = response.body().to_vec();
    let body_string = String::from_utf8(body_bytes).unwrap();

    assert_eq!(
        body_string,
        "Hello transform-lambda, this is an AWS Lambda HTTP request"
    );
}
*/
