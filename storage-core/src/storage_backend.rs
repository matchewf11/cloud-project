use serde::Serialize;
use std::{io::Cursor, sync::Arc};

use arrow_csv::reader::{Format, ReaderBuilder};
use parquet::arrow::ArrowWriter;
use crate::object_store::ObjectStore;

pub trait StorageBackend {
    fn load(&self, bytes: &[u8]) -> LoadResponse { todo!() }
    fn query(&self) {}
}

#[derive(Serialize)]
pub struct LoadResponse {

}

pub struct Parquet<T: ObjectStore> {
    object_store: T,
}

impl<T: ObjectStore> Parquet<T> {
    pub fn new(object_store: T) -> Self {
        Self { object_store }
    }

    fn from_csv(bytes: &[u8]) -> Vec<u8> {
        let (format, _) = Format::default().infer_format(Cursor::new(&bytes), Some(100)).unwrap();
        let (schema, _) = format.infer_schema(Cursor::new(&bytes), Some(100)).unwrap();
        let schema = Arc::new(schema);
        let mut reader = ReaderBuilder::new(schema.clone())
            .with_header(true)
            .build(Cursor::new(bytes)).unwrap();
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
    fn load(&self, bytes: &[u8]) -> LoadResponse {
        // TODO: put this in s3
        // Self::from_csv(bytes)
        todo!();
    }
}

pub struct PostgreSql;


pub struct Sqlite;
