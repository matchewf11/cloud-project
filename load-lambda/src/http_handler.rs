use lambda_http::{Body, Error, Request, Response, RequestPayloadExt};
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
    Ok(Response::new(Body::from(serde_json::to_vec(&storage.load(&contents)).unwrap())))
}
