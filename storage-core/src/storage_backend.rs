use aws_sdk_s3::Client;
use polars::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fs, future::Future, io::Cursor, sync::Arc};
use uuid::Uuid;

use crate::object_store::ObjectStore;
use arrow_csv::reader::{Format, ReaderBuilder};
use parquet::arrow::ArrowWriter;
use rusqlite::{Connection, params_from_iter, types::ValueRef};
use sqlx::{Column, PgPool, Postgres, QueryBuilder, Row, TypeInfo, postgres::PgPoolCopyExt};

pub enum Backend {
    Sqlite(Sqlite<Client>),
    Parquet(Parquet<Client>),
    PostgreSql(PostgreSql),
}

impl StorageBackend for Backend {
    async fn load(&self, bytes: &[u8]) -> LoadResponse {
        match self {
            Self::Sqlite(s) => s.load(bytes).await,
            Self::Parquet(s) => s.load(bytes).await,
            Self::PostgreSql(s) => s.load(bytes).await,
        }
    }

    async fn query(&self, req: QueryLamRequest) -> serde_json::Value {
        match self {
            Self::Sqlite(s) => s.query(req).await,
            Self::Parquet(s) => s.query(req).await,
            Self::PostgreSql(s) => s.query(req).await,
        }
    }
}

#[derive(Deserialize)]
struct QueryRequestItem {
    aggr: Option<String>,
    col: String,
    filter: Option<String>,
}

#[derive(Deserialize)]
pub struct QueryLamRequest {
    path: String,
    items: Vec<QueryRequestItem>,
}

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

    fn query(&self, req: QueryLamRequest) -> impl Future<Output = serde_json::Value>;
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

    async fn query(&self, req: QueryLamRequest) -> serde_json::Value {
        let contents: Vec<u8> = self.client.get(req.path).await.unwrap();

        // row, filter
        // <row> = <filter>
        let filters: Vec<(String, String)> = req
            .items
            .iter()
            .filter_map(|i| {
                let Some(filter) = &i.filter else {
                    return None;
                };

                Some((i.col.clone(), filter.to_string()))
            })
            .collect();

        let group_bys: Vec<String> = req
            .items
            .iter()
            .filter_map(|i| {
                if i.aggr.is_none() {
                    Some(i.col.clone())
                } else {
                    None
                }
            })
            .collect();

        // Val, aggr
        let vals: Vec<(String, String)> = req
            .items
            .iter()
            .filter_map(|i| {
                if let Some(aggr) = i.aggr.clone() {
                    Some((i.col.clone(), aggr))
                } else {
                    None
                }
            })
            .collect();

        let cursor = Cursor::new(contents);
        let mut df = ParquetReader::new(cursor).finish().unwrap();
        let mut lazy = df.lazy();

        for (column, value) in filters {
            lazy = lazy.filter(col(&column).cast(DataType::String).eq(lit(value)));
        }

        let mut aggregations = Vec::new();

        for (column, aggr) in vals {
            let expression = match aggr.to_lowercase().as_str() {
                "sum" => col(&column).sum(),
                "avg" | "mean" => col(&column).mean(),
                "min" => col(&column).min(),
                "max" => col(&column).max(),
                "count" => col(&column).count(),
                _ => panic!(),
            };

            aggregations.push(expression.alias(format!("{aggr}_{column}")));
        }

        // Group and aggregate, or aggregate the entire filtered DataFrame.
        let result = if group_bys.is_empty() {
            lazy.select(aggregations).collect()
        } else {
            let group_exprs: Vec<Expr> = group_bys.iter().map(|column| col(column)).collect();

            lazy.group_by(group_exprs).agg(aggregations).collect()
        };

        df = result.unwrap();

        // Serialize the resulting DataFrame.
        let mut output = Vec::new();
        JsonWriter::new(&mut output).finish(&mut df).unwrap();
        serde_json::from_slice(&output).unwrap()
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

    async fn query(&self, req: QueryLamRequest) -> serde_json::Value {
        let contents: Vec<u8> = self.client.get(&req.path).await.unwrap();
        let file = format!("/tmp/{}.db", &req.path);
        tokio::fs::create_dir_all("/tmp/load").await.unwrap();
        tokio::fs::write(&file, contents).await.unwrap();

        let conn = rusqlite::Connection::open(file).unwrap();

        let filters: Vec<(String, String)> = req
            .items
            .iter()
            .filter_map(|i| {
                let Some(filter) = &i.filter else {
                    return None;
                };

                Some((i.col.clone(), filter.to_string()))
            })
            .collect();

        let group_bys: Vec<String> = req
            .items
            .iter()
            .filter_map(|i| {
                if i.aggr.is_none() {
                    Some(i.col.clone())
                } else {
                    None
                }
            })
            .collect();

        let vals: Vec<(String, String)> = req
            .items
            .iter()
            .filter_map(|i| {
                if let Some(aggr) = i.aggr.clone() {
                    Some((i.col.clone(), aggr))
                } else {
                    None
                }
            })
            .collect();

        // then do the query
        let mut select: Vec<String> = group_bys.clone();

        select.extend(
            vals.iter()
                .map(|(col, aggr)| format!("{aggr}({col}) AS {aggr}_{col}")),
        );

        let mut query = format!("SELECT {} FROM sales WHERE TRUE", select.join(", "));

        for (col, filter) in &filters {
            query.push_str(&format!(" AND {col} = {filter}"));
        }

        if !group_bys.is_empty() {
            query.push_str(&format!(" GROUP BY {}", group_bys.join(", ")));
        }

        // Execute query
        let mut stmt = conn.prepare(&query).unwrap();
        let column_count = stmt.column_count();

        let rows = stmt
            .query_map([], |row| {
                let mut obj = serde_json::Map::new();

                for i in 0..column_count {
                    let name = row.as_ref().column_name(i)?.to_string();

                    let value = match row.get_ref(i)? {
                        ValueRef::Null => serde_json::Value::Null,
                        ValueRef::Integer(v) => v.into(),
                        ValueRef::Real(v) => serde_json::Number::from_f64(v)
                            .map(serde_json::Value::Number)
                            .unwrap_or(serde_json::Value::Null),
                        ValueRef::Text(v) => String::from_utf8_lossy(v).to_string().into(),
                        ValueRef::Blob(v) => {
                            serde_json::Value::Array(v.iter().map(|b| (*b).into()).collect())
                        }
                    };

                    obj.insert(name, value);
                }

                Ok(serde_json::Value::Object(obj))
            })
            .unwrap();

        let result: Vec<serde_json::Value> = rows.map(|row| row.unwrap()).collect();

        serde_json::Value::Array(result)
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

    async fn query(&self, req: QueryLamRequest) -> serde_json::Value {
        let filters: Vec<(String, String)> = req
            .items
            .iter()
            .filter_map(|i| {
                let filter = i.filter.as_ref()?;
                Some((i.col.clone(), filter.clone()))
            })
            .collect();

        let group_bys: Vec<String> = req
            .items
            .iter()
            .filter_map(|i| {
                if i.aggr.is_none() {
                    Some(i.col.clone())
                } else {
                    None
                }
            })
            .collect();

        let vals: Vec<(String, String)> = req
            .items
            .iter()
            .filter_map(|i| i.aggr.as_ref().map(|aggr| (i.col.clone(), aggr.clone())))
            .collect();

        // Only permit actual sales table columns.
        let valid_columns = [
            "gross_margin",
            "order_processing_time",
            "region",
            "country",
            "item_type",
            "sales_channel",
            "order_priority",
            "order_date",
            "order_id",
            "ship_date",
            "units_sold",
            "unit_price",
            "unit_cost",
            "total_revenue",
            "total_cost",
            "total_profit",
        ];

        for col in group_bys
            .iter()
            .chain(vals.iter().map(|(col, _)| col))
            .chain(filters.iter().map(|(col, _)| col))
        {
            assert!(valid_columns.contains(&col.as_str()));
        }

        let mut select: Vec<String> = group_bys.clone();

        for (col, aggr) in &vals {
            let aggr = aggr.to_lowercase();

            assert!(matches!(
                aggr.as_str(),
                "sum" | "avg" | "mean" | "min" | "max" | "count"
            ));

            let aggr = if aggr == "mean" { "avg" } else { &aggr };

            select.push(format!("{aggr}({col}) AS \"{aggr}_{col}\""));
        }

        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(format!(
            "SELECT {} FROM sales WHERE batch_id = ",
            select.join(", ")
        ));

        qb.push_bind(&req.path).push("::uuid");

        for (col, filter) in &filters {
            qb.push(" AND ").push(col).push(" = ").push_bind(filter);
        }

        if !group_bys.is_empty() {
            qb.push(" GROUP BY ").push(group_bys.join(", "));
        }

        let rows = qb.build().fetch_all(&self.pool).await.unwrap();

        // Convert PostgreSQL rows into JSON objects.
        let mut result = Vec::new();

        for row in rows {
            let mut obj = serde_json::Map::new();

            for (i, column) in row.columns().iter().enumerate() {
                let name = column.name().to_string();

                let value = match column.type_info().name() {
                    "INT8" => row
                        .try_get::<Option<i64>, _>(i)
                        .unwrap()
                        .map(serde_json::Value::from)
                        .unwrap_or(serde_json::Value::Null),

                    "INT4" => row
                        .try_get::<Option<i32>, _>(i)
                        .unwrap()
                        .map(serde_json::Value::from)
                        .unwrap_or(serde_json::Value::Null),

                    "FLOAT8" => row
                        .try_get::<Option<f64>, _>(i)
                        .unwrap()
                        .and_then(serde_json::Number::from_f64)
                        .map(serde_json::Value::Number)
                        .unwrap_or(serde_json::Value::Null),

                    "FLOAT4" => row
                        .try_get::<Option<f32>, _>(i)
                        .unwrap()
                        .and_then(|v| serde_json::Number::from_f64(v as f64))
                        .map(serde_json::Value::Number)
                        .unwrap_or(serde_json::Value::Null),

                    _ => row
                        .try_get::<Option<String>, _>(i)
                        .unwrap()
                        .map(serde_json::Value::from)
                        .unwrap_or(serde_json::Value::Null),
                };

                obj.insert(name, value);
            }

            result.push(serde_json::Value::Object(obj));
        }

        serde_json::Value::Array(result)
    }
}
