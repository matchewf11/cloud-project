use chrono::NaiveDate;
use lambda_http::{Body, Error, Request, Response};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io;
use storage_core::object_store::ObjectStore;
use uuid::Uuid;

#[cfg(test)]
mod tests;

#[derive(Deserialize, Serialize, Debug)]
enum OrderPriority {
    #[serde(alias = "L")]
    Low,
    #[serde(alias = "M")]
    Medium,
    #[serde(alias = "H")]
    High,
    #[serde(alias = "C")]
    Critical,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Row {
    #[serde(rename = "Region")]
    region: String,
    #[serde(rename = "Country")]
    country: String,
    #[serde(rename = "Item Type")]
    item_type: String,
    #[serde(rename = "Sales Channel")]
    sales_channel: String,
    #[serde(rename = "Order Priority")]
    order_priority: OrderPriority,
    #[serde(rename = "Order Date")]
    order_date: String,
    #[serde(rename = "Order ID")]
    order_id: String,
    #[serde(rename = "Ship Date")]
    ship_date: String,
    #[serde(rename = "Units Sold")]
    units_sold: u32,
    #[serde(rename = "Unit Price")]
    unit_price: String,
    #[serde(rename = "Unit Cost")]
    unit_cost: String,
    #[serde(rename = "Total Revenue")]
    total_revenue: String,
    #[serde(rename = "Total Cost")]
    total_cost: String,
    #[serde(rename = "Total Profit")]
    total_profit: String,
}

#[derive(Serialize, Debug)]
#[cfg_attr(test, derive(Deserialize))]
#[serde(deny_unknown_fields)]
struct UpdatedRow {
    // 3. Add a [Gross Margin] column. The Gross Margin Column is a percentage calculated using the
    //   formula: [Total Profit] / [Total Revenue]. It is stored as a floating point value (e.g 0.25 for
    //   25% profit).
    #[serde(rename = "Gross Margin")]
    gross_margin: String,
    // 1. Add column [Order Processing Time] column that stores an integer value representing the
    //    number of days between the [Order Date] and [Ship Date]
    #[serde(rename = "Order Processing Time")]
    order_processing_time: String,
    #[serde(rename = "Region")]
    region: String,
    #[serde(rename = "Country")]
    country: String,
    #[serde(rename = "Item Type")]
    item_type: String,
    #[serde(rename = "Sales Channel")]
    sales_channel: String,
    #[serde(rename = "Order Priority")]
    order_priority: OrderPriority,
    #[serde(rename = "Order Date")]
    order_date: String,
    #[serde(rename = "Order ID")]
    order_id: String,
    #[serde(rename = "Ship Date")]
    ship_date: String,
    #[serde(rename = "Units Sold")]
    units_sold: u32,
    #[serde(rename = "Unit Price")]
    unit_price: String,
    #[serde(rename = "Unit Cost")]
    unit_cost: String,
    #[serde(rename = "Total Revenue")]
    total_revenue: String,
    #[serde(rename = "Total Cost")]
    total_cost: String,
    #[serde(rename = "Total Profit")]
    total_profit: String,
}

impl Row {
    fn update(self) -> UpdatedRow {
        UpdatedRow {
            gross_margin: self.gross_margin(),
            order_processing_time: self.order_processing_time(),
            region: self.region,
            country: self.country,
            item_type: self.item_type,
            sales_channel: self.sales_channel,
            order_date: self.order_date,
            order_id: self.order_id,
            ship_date: self.ship_date,
            units_sold: self.units_sold,
            unit_price: self.unit_price,
            unit_cost: self.unit_cost,
            total_revenue: self.total_revenue,
            total_cost: self.total_cost,
            total_profit: self.total_profit,
            order_priority: self.order_priority,
        }
    }

    fn order_processing_time(&self) -> String {
        let order_date = NaiveDate::parse_from_str(&self.order_date, "%m/%d/%Y").unwrap();
        let ship_date = NaiveDate::parse_from_str(&self.ship_date, "%m/%d/%Y").unwrap();
        (order_date - ship_date).num_days().abs().to_string()
    }

    fn gross_margin(&self) -> String {
        format!(
            "{:.2}",
            self.total_profit.parse::<f32>().unwrap() / self.total_revenue.parse::<f32>().unwrap()
        )
    }
}

pub async fn function_handler<T: ObjectStore>(
    client: &T,
    event: Request,
) -> Result<Response<Body>, Error> {
    let bytes = match event.body() {
        Body::Binary(bytes) => bytes.as_slice(),
        Body::Text(bytes) => bytes.as_bytes(),
        _ => return Err(Box::new(io::Error::other("Only can accept bytes"))),
    };

    let csv_reader = csv::Reader::from_reader(bytes);
    let iter = csv_reader.into_deserialize();
    let mut csv_writer = csv::Writer::from_writer(Vec::new());

    let mut order_ids: HashSet<String> = HashSet::new();
    for result in iter {
        let record: Row = result?;
        let updated = record.update();

        // Dedupe order ids
        if order_ids.insert(updated.order_id.clone()) {
            csv_writer.serialize(updated)?;
        }
    }
    let file_name = format!("transformed/{}.csv", Uuid::new_v4());
    client
        .upload(&file_name, &csv_writer.into_inner()?)
        .await
        .unwrap();
    let resp = Response::builder()
        .status(200)
        .header("content-type", "text/plain")
        .body(file_name.clone().into())
        .map_err(Box::new)?;

    Ok(resp)
}
