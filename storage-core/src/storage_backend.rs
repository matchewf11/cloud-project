use serde::Serialize;
use std::{io::Cursor, sync::Arc, future::Future, fs};
use uuid::Uuid;

use crate::object_store::ObjectStore;
use arrow_csv::reader::{Format, ReaderBuilder};
use parquet::arrow::ArrowWriter;
use rusqlite::Connection;

pub trait StorageBackend {
    fn load(&self, _bytes: &[u8]) -> impl Future<Output = LoadResponse> {
        async {
            LoadResponse { path: String::from("Oops") }
        }
    }
    fn query(&self) {}
}

#[derive(Serialize)]
pub struct LoadResponse {
    path: String,
}

pub struct Parquet<T: ObjectStore> {
    client: T,
}

impl<T: ObjectStore> Parquet<T> {
    pub fn new(client: T) -> Self {
        Self { client }
    }

    fn from_csv(bytes: &[u8]) -> Vec<u8> {
        let (format, _) = Format::default()
            .infer_format(Cursor::new(&bytes), Some(100))
            .unwrap();
        let (schema, _) = format.infer_schema(Cursor::new(&bytes), Some(100)).unwrap();
        let schema = Arc::new(schema);
        let mut reader = ReaderBuilder::new(schema.clone())
            .with_header(true)
            .build(Cursor::new(bytes))
            .unwrap();
        let output = Vec::new();
        let mut writer = ArrowWriter::try_new(output, schema, None).unwrap();
        for batch in &mut reader {
            writer.write(&batch.unwrap()).unwrap();
        }
        let parquet_bytes = writer.into_inner().unwrap();
        parquet_bytes
    }
}

impl<T: ObjectStore> StorageBackend for Parquet<T> {
    async fn load(&self, bytes: &[u8]) -> LoadResponse {
        let bytes = Self::from_csv(bytes);
        let filename = format!("load/{}.csv", Uuid::new_v4());

        self.client.upload(&filename, &bytes).await.unwrap();

        LoadResponse { path: filename }
    }
}

pub struct PostgreSql;

pub struct Sqlite<T> {
    client: T,
}

impl<T: ObjectStore> Sqlite<T> {
    pub fn new(client: T) -> Self {
        Self { client }
    }
}

impl<T: ObjectStore> StorageBackend for Sqlite<T> {
    async fn load(&self, bytes: &[u8]) -> LoadResponse {
        let id = Uuid::new_v4();
        let conn = Connection::open(format!("/tmp/{}.db", id));

        // TODO: load in all the data!!!!!!!!!!!!!!!!!!!!!!!!!!!!

        let bytes: Vec<u8> = fs::read(format!("/tmp/{}.db", id)).unwrap();
        let filename = format!("load/{}.csv", id);
        self.client.upload(&filename, &bytes).await.unwrap();
        LoadResponse { path: filename }
    }
}
