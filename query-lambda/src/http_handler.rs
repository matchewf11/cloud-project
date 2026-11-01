use lambda_http::{Body, Error, Request, Response};

// QUERY LAMBDA:
// Request is JSON and will take in a query
// and return the result
pub async fn function_handler(_event: Request) -> Result<Response<Body>, Error> {
    todo!();
}
