// use yfinance_rs::core::conversions::money_to_f64;
use yfinance_rs::{ScreenBuilder, YfClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = YfClient::default();

    // --- Screening for  Tickers ---
    let query = "day_gainers";
    println!("--- Searching for '{query}' ---");

    let screen_results = ScreenBuilder::new(&client, query).fetch().await?;

    println!("Found {} quotes:", screen_results.quotes.len());
    for quote in screen_results.quotes {
        let name = quote
            .shortname
            .unwrap_or_else(|| quote.longname.unwrap_or_default());
        let exchange = quote.exchange.unwrap_or_default();
        let type_disp = quote.type_disp.unwrap_or_default();
        let change = quote.change_percent.unwrap_or_default();
        println!(
            "  - {}: {} ({}) on {} change {} %",
            quote.symbol, name, type_disp, exchange, change
        );
    }
    println!("--------------------------------------");

    Ok(())
}
