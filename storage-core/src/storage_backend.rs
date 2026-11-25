use serde::Serialize;

pub trait StorageBackend {
    fn load(&self, bytes: &[u8]) -> LoadResponse { todo!() }
    fn query(&self) {}
}

#[derive(Serialize)]
pub struct LoadResponse {

}

pub struct Parquet;

impl StorageBackend for Parquet {}

pub struct PostgreSql;


pub struct Sqlite;
