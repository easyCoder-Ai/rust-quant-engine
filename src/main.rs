mod charts;
mod indicators;
mod models;

use csv::Reader;
use indicators::{
    bollinger_bands,
    ema,
    macd,
    rsi,
    sma,
};
use models::PriceData;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let mut rdr =
        Reader::from_path("data/prices.csv")?;

    let mut closes = Vec::new();

    for result in rdr.deserialize() {

        match result {

            Ok(record) => {
                let record: PriceData = record;

                closes.push(record.close);
            }

            Err(err) => {
                println!("Skipping bad row: {:?}", err);
            }
        }
    }

    println!("Loaded {} prices", closes.len());

    let sma_values = sma(&closes, 5);

    let ema_values = ema(&closes, 5);

    let rsi_values = rsi(&closes, 5);

    let macd_values = macd(&closes);

    let (
        middle_band,
        upper_band,
        lower_band,
    ) = bollinger_bands(&closes, 5);

    println!("\nSMA:");
    println!("{:?}", sma_values);

    println!("\nEMA:");
    println!("{:?}", ema_values);

    println!("\nRSI:");
    println!("{:?}", rsi_values);

    println!("\nMACD:");
    println!("{:?}", macd_values);

    charts::draw_chart(
        &closes,
        &sma_values,
        &ema_values,
        &upper_band,
        &lower_band,
    )?;

    println!("\nChart saved as chart.png");

    Ok(())
}