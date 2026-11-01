use lambda_http::{Body, Error, Request, RequestExt, Response};

// TRANSFORM LAMBDA:
// Revieces CSV as a part of data payload or through
// s3 file pointer.
// DO the tranformations and write them out to s3.

#[cfg(test)]
mod tests;

pub async fn function_handler(event: Request) -> Result<Response<Body>, Error> {
    todo!();
}

/*
pub(crate) async fn function_handler(event: Request) -> Result<Response<Body>, Error> {
    // Extract some useful information from the request
    let who = event
        .query_string_parameters_ref()
        .and_then(|params| params.first("name"))
        .unwrap_or("world");
    let message = format!("Hello {who}, this is an AWS Lambda HTTP request");

    // Return something that implements IntoResponse.
    // It will be serialized to the right response event automatically by the runtime
    let resp = Response::builder()
        .status(200)
        .header("content-type", "text/html")
        .body(message.into())
        .map_err(Box::new)?;
    Ok(resp)
}
*/
