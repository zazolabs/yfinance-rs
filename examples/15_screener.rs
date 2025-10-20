// use yfinance_rs::core::conversions::money_to_f64;
use yfinance_rs::{ScreenBuilder, YfClient};
use yfinance_rs::screener::predefined::PREDEFINED_SCREENER_QUERIES;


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

    // --- Screening for  Tickers ---
    let screener_name = "undervalued_growth_stocks";
    if let Some(screener_details) = PREDEFINED_SCREENER_QUERIES.get(screener_name) {
        // Serialize the details to a JSON string
        println!("Query'{:?}'", screener_details);
        let json_output = serde_json::to_string_pretty(&screener_details).unwrap();
        println!("Details for '{}':\n{}", screener_name, json_output);

        // println!("--- Searching for '{query}' ---");
        let screen_results = ScreenBuilder::new(&client, json_output).fetch().await?;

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
    } else {
        println!("Screener '{}' not found.", screener_name);
    }

    Ok(())
}
