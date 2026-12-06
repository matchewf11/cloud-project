use serde::Serialize;
use std::{fs, future::Future, io::Cursor, sync::Arc};
use uuid::Uuid;

use crate::object_store::ObjectStore;
use arrow_csv::reader::{Format, ReaderBuilder};
use parquet::arrow::ArrowWriter;
use rusqlite::{Connection, params_from_iter};

pub trait StorageBackend {
    fn load(&self, _bytes: &[u8]) -> impl Future<Output = LoadResponse> {
        async {
            LoadResponse {
                path: String::from("Oops"),
            }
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
        let filename = format!("load/{}.parquet", Uuid::new_v4());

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

    pub fn client(&self) -> &T {
        &self.client
    }
}

impl<T: ObjectStore> StorageBackend for Sqlite<T> {
    async fn load(&self, bytes: &[u8]) -> LoadResponse {
        let id = Uuid::new_v4();
        let tmp_path = format!("/tmp/{id}.db");
        {
            let mut conn = Connection::open(&tmp_path).unwrap();

            // creates table in db
            conn.execute_batch(
                r"
                CREATE TABLE IF NOT EXISTS sales (
                    order_id TEXT PRIMARY KEY,
                    region TEXT NOT NULL,
                    country TEXT NOT NULL,
                    item_type TEXT NOT NULL,
                    sales_channel TEXT NOT NULL,
                    order_priority TEXT NOT NULL
                        CHECK (order_priority IN ('Low', 'Medium', 'High', 'Critical')),
                    order_date TEXT NOT NULL,
                    ship_date TEXT NOT NULL,
                    units_sold INTEGER NOT NULL CHECK (units_sold >= 0),
                    unit_price REAL NOT NULL,
                    unit_cost REAL NOT NULL,
                    total_revenue REAL NOT NULL,
                    total_cost REAL NOT NULL,
                    total_profit REAL NOT NULL,
                    gross_margin REAL NOT NULL,
                    order_processing_time INTEGER NOT NULL
                        CHECK (order_processing_time >= 0)
                );
                ",
            )
            .unwrap();

            // puts csv file from transform lambda into db
            let tx = conn.transaction().unwrap();
            {
                let mut stmt = tx
                    .prepare(
                        "INSERT INTO sales (
                            gross_margin, order_processing_time, region, country,
                            item_type, sales_channel, order_priority, order_date,
                            order_id, ship_date, units_sold, unit_price,
                            unit_cost, total_revenue, total_cost, total_profit
                        ) VALUES (
                            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                            ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16
                        )",
                    )
                    .unwrap();

                let mut reader = csv::Reader::from_reader(bytes);
                for result in reader.records() {
                    let record = result.unwrap();
                    stmt.execute(params_from_iter(record.iter())).unwrap();
                }
            }
            tx.commit().unwrap();
            conn.close().unwrap();
        }

        let bytes: Vec<u8> = fs::read(&tmp_path).unwrap();
        let _ = fs::remove_file(&tmp_path);

        let filename = format!("load/{id}.db");
        self.client.upload(&filename, &bytes).await.unwrap();
        LoadResponse { path: filename }
    }
}
