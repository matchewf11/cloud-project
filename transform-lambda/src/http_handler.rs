use lambda_http::{Body, Error, Request, Response};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

#[derive(Serialize, Debug)]
enum OrderPriorityV {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Deserialize, Debug)]
enum OrderPriority {
    L,
    M,
    H,
    C,
}

#[derive(Serialize, Debug)]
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
    order_priority: OrderPriorityV,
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

impl Row {
    fn update(self) -> UpdatedRow {
        UpdatedRow {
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

            // TODO
            gross_margin: String::new(),
            order_processing_time: String::new(),
            order_priority: OrderPriorityV::Low,
        }
    }
}

pub async fn function_handler(event: Request) -> Result<Response<Body>, Error> {
    // CSV File in bytes
    let bytes = match event.body() {
        Body::Binary(bytes) => bytes,
        _ => unreachable!(),
    };

    // TODO: use into_deserialize
    let mut csv_reader = csv::Reader::from_reader(bytes.as_slice());
    let mut iter = csv_reader.into_deserialize();
    let csv_writer = csv::Writer::from_writer(Vec::new());

    while let Some(result) = iter.next() {
        let record: Row = result.unwrap();
        let updated = record.update();
        csv_writer.write_record(updated);
    }

    let resp = Response::builder()
        .status(200)
        .header("content-type", "text/plain")
        .body(csv_writer.into_inner().unwrap().into())
        .map_err(Box::new)?;

    Ok(resp)
}
