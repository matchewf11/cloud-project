use lambda_http::{Body, Error, Request, RequestExt, Response};

// LOAD LAMBDA:
// The goal of this is to take a pointer to a CSV and store
// it to a single table relational database
pub async fn function_handler(event: Request) -> Result<Response<Body>, Error> {
    todo!();
}
