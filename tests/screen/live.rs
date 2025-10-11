use yfinance_rs::{ScreenBuilder, YfClient};

#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_screen_smoke_and_or_record() {
    if !crate::common::live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    // Keep the query simple/stable so the recorded fixture is reusable.
    let query = "day_gainers";

    let resp = ScreenBuilder::new(&client, query).fetch().await.unwrap();

    if !crate::common::is_recording() {
        assert!(!resp.quotes.is_empty());
        // FIXME: How to test live day_gainers/day_loosers
        // only expect not empty quotes
        // let has_aapl = resp.quotes.iter().any(|q| q.symbol == "AAPL");
        // assert!(has_aapl, "expected AAPL among search results for 'apple'");
    }
}
