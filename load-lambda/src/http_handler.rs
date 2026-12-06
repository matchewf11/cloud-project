use aws_sdk_s3::Client;
use lambda_http::{Body, Error, Request, RequestPayloadExt, Response};
use serde::Deserialize;
use storage_core::{
    object_store::ObjectStore,
    storage_backend::{Parquet, PostgreSql, Sqlite, StorageBackend},
};

pub enum Backend {
    Sqlite(Sqlite<Client>),
    Parquet(Parquet<Client>),
    PostgreSql(PostgreSql),
}

#[derive(Deserialize)]
struct LoadRequest {
    path: String,
}

// LOAD LAMBDA:
// The goal of this is to take a pointer to a CSV and store it to a single table relational database
pub async fn function_handler<T: ObjectStore>(
    client: &T,
    storage: &Backend,
    event: Request,
) -> Result<Response<Body>, Error> {
    let path = event.payload::<LoadRequest>().unwrap().unwrap().path;
    let contents = client.get(path).await.unwrap();

    let resp = match storage {
        Backend::Sqlite(s) => s.load(&contents).await,
        Backend::Parquet(s) => s.load(&contents).await,
        Backend::PostgreSql(s) => s.load(&contents).await,
    };

    let resp_json = serde_json::to_vec(&resp).unwrap();

    Ok(Response::new(Body::from(resp_json)))
}
