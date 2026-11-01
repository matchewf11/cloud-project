use lambda_http::{Body, Error, Request, Response};

#[cfg(test)]
mod tests;

pub async fn function_handler(event: Request) -> Result<Response<Body>, Error> {
    /*
    1. Add column [Order Processing Time] column that stores an integer value representing the
    number of days between the [Order Date] and [Ship Date]
    2. Transform [Order Priority] column:
    L to “Low”
    M to “Medium”
    H to “High”
    C to “Critical”
    3. Add a [Gross Margin] column. The Gross Margin Column is a percentage calculated using the
    formula: [Total Profit] / [Total Revenue]. It is stored as a floating point value (e.g 0.25 for 25%
    profit).
    4. Remove duplicate data identified by [Order ID]. Any record having an a duplicate [Order ID] that
    has already been processed will be ignored.
    */

    /*
    // CSV File in bytes
    let bytes = match event.body() {
        Body::Binary(bytes) => bytes,
        _ => unreachable!(),
    };

    let mut csv_reader = csv::Reader::from_reader(bytes.as_slice());
    let headers = csv_reader.headers().unwrap();

    headers.push_field("Order Processing Time");
    headers.push_field("Gross Margin");

    let mut csv_writer = csv::Writer::from_writer(Vec::new());
    csv_writer.write_record(headers).unwrap();

    // TODO: write it to S3

    let resp = Response::builder()
        .status(200)
        .header("content-type", "text/plain")
        .body(csv_writer.into_inner().unwrap().into())
        .map_err(Box::new)?;

    Ok(resp)
    */
    todo!();
}
