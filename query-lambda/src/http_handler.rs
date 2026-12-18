use lambda_http::{Body, Error, Request, RequestPayloadExt, Response};
use storage_core::{
    object_store::ObjectStore,
    storage_backend::{Backend, QueryLamRequest, StorageBackend},
};

pub async fn function_handler<T: ObjectStore>(
    _client: &T,
    storage: &Backend,
    event: Request,
) -> Result<Response<Body>, Error> {
    let request: QueryLamRequest = event.payload()?.unwrap();
    let resp = storage.query(request).await;
    let body = serde_json::to_vec(&resp)?;
    let response = Response::builder()
        .status(200)
        .header("content-type", "application/json")
        .body(Body::from(body))?;
    Ok(response)
}
