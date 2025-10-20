use httpmock::Method::GET;
use httpmock::MockServer;
use url::Url;
use yfinance_rs::{ScreenBuilder, YfClient};

fn fixture(endpoint: &str, key: &str) -> String {
    crate::common::fixture(endpoint, key, "json")
}

#[tokio::test]
async fn offline_screen_uses_recorded_fixture() {
    // Query we'll use for fixture key
    let query = "day_gainers";
    let server = MockServer::start();

    // Mock Yahoo /v1/finance/screener with expected params
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/v1/finance/screener/predefined/saved")
            .query_param("q", query)
            .query_param("quotesCount", "10")
            .query_param("newsCount", "0")
            .query_param("listsCount", "0");
        then.status(200)
            .header("content-type", "application/json")
            .body(fixture("day_gainers", query));
    });

    let client = YfClient::builder().build().unwrap();

    let resp = ScreenBuilder::new(&client, query)
        .screen_base(Url::parse(&format!("{}/v1/finance/screener/predefined/saved", server.base_url())).unwrap())
        .fetch()
        .await
        .unwrap();

    mock.assert();
    // Count should reflect the number of quotes in the fixture
    assert_eq!(
        resp.count,
        Some(u32::try_from(resp.quotes.len()).unwrap_or(u32::MAX)),
        "record with YF_RECORD=1 first"
    );
    assert!(!resp.quotes.is_empty(), "record with YF_RECORD=1 first");
    assert!(
        resp.quotes
            .iter()
            .any(|q| q.symbol == "ENVX" || q.shortname.as_deref() == Some("Enovix Corporation"))
    );
}
