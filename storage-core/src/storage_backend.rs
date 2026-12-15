use serde::{Deserialize, Serialize};
use std::{fs, future::Future, io::Cursor, sync::Arc};
use uuid::Uuid;

use crate::object_store::ObjectStore;
use arrow_csv::reader::{Format, ReaderBuilder};
use parquet::arrow::ArrowWriter;
use rusqlite::{Connection, params_from_iter};
use sqlx::{PgPool, Postgres, QueryBuilder, postgres::PgPoolCopyExt};

#[derive(Debug, Default, Deserialize)]
pub struct QueryRequest {
    pub path: String,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub item_type: Option<String>,
    #[serde(default)]
    pub sales_channel: Option<String>,
    #[serde(default)]
    pub order_priority: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct QueryResponse {
    pub total_orders: i64,
    pub total_units_sold: i64,
    pub total_revenue: f64,
    pub total_cost: f64,
    pub total_profit: f64,
    pub avg_gross_margin: f64,
    pub avg_processing_time: f64,
}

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

pub struct PostgreSql {
    pool: PgPool,
}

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

const CREATE_SALES_TABLE_SQL: &str = r"
CREATE TABLE IF NOT EXISTS sales (
    batch_id UUID NOT NULL,
    gross_margin DOUBLE PRECISION NOT NULL,
    order_processing_time INTEGER NOT NULL CHECK (order_processing_time >= 0),
    region TEXT NOT NULL,
    country TEXT NOT NULL,
    item_type TEXT NOT NULL,
    sales_channel TEXT NOT NULL,
    order_priority TEXT NOT NULL
        CHECK (order_priority IN ('Low', 'Medium', 'High', 'Critical')),
    order_date TEXT NOT NULL,
    order_id TEXT NOT NULL,
    ship_date TEXT NOT NULL,
    units_sold INTEGER NOT NULL CHECK (units_sold >= 0),
    unit_price DOUBLE PRECISION NOT NULL,
    unit_cost DOUBLE PRECISION NOT NULL,
    total_revenue DOUBLE PRECISION NOT NULL,
    total_cost DOUBLE PRECISION NOT NULL,
    total_profit DOUBLE PRECISION NOT NULL,
    PRIMARY KEY (batch_id, order_id)
);
";

impl PostgreSql {
    pub async fn connect(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPool::connect(database_url).await?;
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn load_csv(
        &self,
        csv_bytes: &[u8],
    ) -> Result<Uuid, Box<dyn std::error::Error + Send + Sync>> {
        sqlx::query(CREATE_SALES_TABLE_SQL)
            .execute(&self.pool)
            .await?;

        let batch_id = Uuid::new_v4();
        let batch_id_str = batch_id.to_string();

        let mut rdr = csv::Reader::from_reader(csv_bytes);
        let mut wtr = csv::WriterBuilder::new()
            .has_headers(false)
            .from_writer(Vec::new());

        for result in rdr.records() {
            let record = result?;
            wtr.write_field(&batch_id_str)?;
            for field in record.iter() {
                wtr.write_field(field)?;
            }
            wtr.write_record(None::<&[u8]>)?;
        }
        let copy_buf = wtr.into_inner()?;

        let mut copy = self
            .pool
            .copy_in_raw(
                "COPY sales (
                    batch_id, gross_margin, order_processing_time, region, country,
                    item_type, sales_channel, order_priority, order_date, order_id,
                    ship_date, units_sold, unit_price, unit_cost, total_revenue,
                    total_cost, total_profit
                ) FROM STDIN WITH (FORMAT csv)",
            )
            .await?;

        copy.send(copy_buf).await?;
        copy.finish().await?;

        Ok(batch_id)
    }

    pub async fn query_sales(&self, req: &QueryRequest) -> Result<QueryResponse, sqlx::Error> {
        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
            "SELECT
                COUNT(*)::bigint,
                COALESCE(SUM(units_sold), 0)::bigint,
                COALESCE(SUM(total_revenue), 0.0)::double precision,
                COALESCE(SUM(total_cost), 0.0)::double precision,
                COALESCE(SUM(total_profit), 0.0)::double precision,
                COALESCE(AVG(gross_margin), 0.0)::double precision,
                COALESCE(AVG(order_processing_time), 0.0)::double precision
             FROM sales
             WHERE batch_id = ",
        );
        qb.push_bind(&req.path).push("::uuid");

        let filters = [
            ("region", &req.region),
            ("country", &req.country),
            ("item_type", &req.item_type),
            ("sales_channel", &req.sales_channel),
            ("order_priority", &req.order_priority),
        ];

        for (col, val) in filters {
            if let Some(v) = val {
                qb.push(" AND ").push(col).push(" = ").push_bind(v);
            }
        }

        let (
            total_orders,
            total_units_sold,
            total_revenue,
            total_cost,
            total_profit,
            avg_gross_margin,
            avg_processing_time,
        ) = qb
            .build_query_as::<(i64, i64, f64, f64, f64, f64, f64)>()
            .fetch_one(&self.pool)
            .await?;

        Ok(QueryResponse {
            total_orders,
            total_units_sold,
            total_revenue,
            total_cost,
            total_profit,
            avg_gross_margin,
            avg_processing_time,
        })
    }
}

impl StorageBackend for PostgreSql {
    async fn load(&self, bytes: &[u8]) -> LoadResponse {
        let batch_id = self.load_csv(bytes).await.unwrap();
        LoadResponse {
            path: batch_id.to_string(),
        }
    }
}
