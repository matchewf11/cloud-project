use lambda_http::{Body, Error, Request, RequestPayloadExt, Response};
use serde::Deserialize;
use storage_core::{object_store::ObjectStore, storage_backend::StorageBackend};

#[derive(Deserialize)]
struct LoadRequest {
    path: String,
}

// LOAD LAMBDA:
// The goal of this is to take a pointer to a CSV and store it to a single table relational database
pub async fn function_handler<T: ObjectStore, S: StorageBackend>(
    client: &T,
    storage: &S,
    event: Request,
) -> Result<Response<Body>, Error> {
    let path = event.payload::<LoadRequest>().unwrap().unwrap().path;
    let contents = client.get(path).await.unwrap();
    let resp = storage.load(&contents).await;
    let resp_json = serde_json::to_vec(&resp).unwrap();

    Ok(Response::new(Body::from(resp_json)))
}
