//! This module provides a collection of predefined screener queries,
//! translating the structure from the yfinance Python library.

use crate::screener::query::{EquityQuery, EquityScreener, FundQuery, FundScreener, ScreenerQuery};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Holds the details for a screener, including sorting options and the query itself.
/// This struct is generic over the screener type (Equity or Fund).
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ScreenerDetails<T: crate::screener::query::ScreenerData> {
    /// Sort result by
    #[serde(rename = "sortField")]
    pub sort_field: &'static str,
    /// Sort type Asc/Desc
    #[serde(rename = "sortType")]
    pub sort_type: &'static str,
    /// Requested count of results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// Return results starting from offset
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// Query 
    pub query: ScreenerQuery<T>,
}

/// An enum to hold either an Equity or a Fund screener configuration.
/// This allows storing both types in a single collection.
#[derive(serde::Serialize, Debug, Clone)]
#[serde(untagged)] // Serialize the inner struct directly without the enum variant name
pub enum PredefinedQuery {
    /// Predefined Query for Equity Screener
    Equity(ScreenerDetails<EquityScreener>),
    /// Predefine Querey for Fund Screener
    Fund(ScreenerDetails<FundScreener>),
}

// --- Lazy Static Initialization of Predefined Queries ---
// This HashMap is initialized only once when first accessed, providing efficient
// and thread-safe access to the predefined screener configurations.
lazy_static! {
    // Allow missing docs since macro generates struct which have no way to be documented
    #[allow(missing_docs)]
    pub static ref PREDEFINED_SCREENER_QUERIES: HashMap<&'static str, PredefinedQuery> = {
        let mut m = HashMap::new();

        // --- Equity Screeners ---

        m.insert("aggressive_small_caps", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "eodvolume", sort_type: "desc", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::is_in("exchange", vec!["NMS", "NYQ"]).unwrap(),
                EquityQuery::lt("epsgrowth.lasttwelvemonths", 15).unwrap(),
            ]).unwrap(),
        }));

        m.insert("day_gainers", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "percentchange", sort_type: "DESC", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::gt("percentchange", 3).unwrap(),
                EquityQuery::eq("region", "us").unwrap(),
                EquityQuery::gte("intradaymarketcap", 2_000_000_000).unwrap(),
                EquityQuery::gte("intradayprice", 5).unwrap(),
                EquityQuery::gt("dayvolume", 15_000).unwrap(),
            ]).unwrap(),
        }));

        m.insert("day_losers", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "percentchange", sort_type: "ASC", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::lt("percentchange", -2.5).unwrap(),
                EquityQuery::eq("region", "us").unwrap(),
                EquityQuery::gte("intradaymarketcap", 2_000_000_000).unwrap(),
                EquityQuery::gte("intradayprice", 5).unwrap(),
                EquityQuery::gt("dayvolume", 20_000).unwrap(),
            ]).unwrap(),
        }));

        m.insert("growth_technology_stocks", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "eodvolume", sort_type: "desc", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::gte("quarterlyrevenuegrowth.quarterly", 25).unwrap(),
                EquityQuery::gte("epsgrowth.lasttwelvemonths", 25).unwrap(),
                EquityQuery::eq("sector", "Technology").unwrap(),
                EquityQuery::is_in("exchange", vec!["NMS", "NYQ"]).unwrap(),
            ]).unwrap(),
        }));

        m.insert("most_actives", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "dayvolume", sort_type: "DESC", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::eq("region", "us").unwrap(),
                EquityQuery::gte("intradaymarketcap", 2_000_000_000).unwrap(),
                EquityQuery::gt("dayvolume", 5_000_000).unwrap(),
            ]).unwrap(),
        }));

        m.insert("most_shorted_stocks", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "short_percentage_of_shares_outstanding.value", sort_type: "DESC", count: Some(25), offset: Some(0),
            query: EquityQuery::and(vec![
                EquityQuery::eq("region", "us").unwrap(),
                EquityQuery::gt("intradayprice", 1).unwrap(),
                EquityQuery::gt("avgdailyvol3m", 200_000).unwrap(),
            ]).unwrap(),
        }));

        m.insert("small_cap_gainers", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "eodvolume", sort_type: "desc", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::lt("intradaymarketcap", 2_000_000_000).unwrap(),
                EquityQuery::is_in("exchange", vec!["NMS", "NYQ"]).unwrap(),
            ]).unwrap(),
        }));

        m.insert("undervalued_growth_stocks", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "eodvolume", sort_type: "DESC", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::btwn("peratio.lasttwelvemonths", 0, 20).unwrap(),
                EquityQuery::lt("pegratio_5y", 1).unwrap(),
                EquityQuery::gte("epsgrowth.lasttwelvemonths", 25).unwrap(),
                EquityQuery::is_in("exchange", vec!["NMS", "NYQ"]).unwrap(),
            ]).unwrap(),
        }));

        m.insert("undervalued_large_caps", PredefinedQuery::Equity(ScreenerDetails {
            sort_field: "eodvolume", sort_type: "desc", count: None, offset: None,
            query: EquityQuery::and(vec![
                EquityQuery::btwn("peratio.lasttwelvemonths", 0, 20).unwrap(),
                EquityQuery::lt("pegratio_5y", 1).unwrap(),
                EquityQuery::btwn("intradaymarketcap", 10_000_000_000.0, 100_000_000_000.0).unwrap(),
                EquityQuery::is_in("exchange", vec!["NMS", "NYQ"]).unwrap(),
            ]).unwrap(),
        }));

        // --- Fund Screeners ---

        m.insert("conservative_foreign_funds", PredefinedQuery::Fund(ScreenerDetails {
            sort_field: "fundnetassets", sort_type: "DESC", count: None, offset: None,
            query: FundQuery::and(vec![
                FundQuery::is_in("categoryname", vec!["Foreign Large Value", "Foreign Large Blend", "Foreign Large Growth", "Foreign Small/Mid Growth", "Foreign Small/Mid Blend", "Foreign Small/Mid Value"]).unwrap(),
                FundQuery::is_in("performanceratingoverall", vec![4, 5]).unwrap(),
                FundQuery::lt("initialinvestment", 100001).unwrap(),
                FundQuery::lt("annualreturnnavy1categoryrank", 50).unwrap(),
                FundQuery::is_in("riskratingoverall", vec![1, 2, 3]).unwrap(),
                FundQuery::eq("exchange", "NAS").unwrap(),
            ]).unwrap(),
        }));

        m.insert("high_yield_bond", PredefinedQuery::Fund(ScreenerDetails {
            sort_field: "fundnetassets", sort_type: "DESC", count: None, offset: None,
            query: FundQuery::and(vec![
                FundQuery::is_in("performanceratingoverall", vec![4, 5]).unwrap(),
                FundQuery::lt("initialinvestment", 100001).unwrap(),
                FundQuery::lt("annualreturnnavy1categoryrank", 50).unwrap(),
                FundQuery::is_in("riskratingoverall", vec![1, 2, 3]).unwrap(),
                FundQuery::eq("categoryname", "High Yield Bond").unwrap(),
                FundQuery::eq("exchange", "NAS").unwrap(),
            ]).unwrap(),
        }));

        m.insert("portfolio_anchors", PredefinedQuery::Fund(ScreenerDetails {
            sort_field: "fundnetassets", sort_type: "DESC", count: None, offset: None,
            query: FundQuery::and(vec![
                FundQuery::eq("categoryname", "Large Blend").unwrap(),
                FundQuery::is_in("performanceratingoverall", vec![4, 5]).unwrap(),
                FundQuery::lt("initialinvestment", 100001).unwrap(),
                FundQuery::lt("annualreturnnavy1categoryrank", 50).unwrap(),
                FundQuery::eq("exchange", "NAS").unwrap(),
            ]).unwrap(),
        }));

        m.insert("solid_large_growth_funds", PredefinedQuery::Fund(ScreenerDetails {
            sort_field: "fundnetassets", sort_type: "DESC", count: None, offset: None,
            query: FundQuery::and(vec![
                FundQuery::eq("categoryname", "Large Growth").unwrap(),
                FundQuery::is_in("performanceratingoverall", vec![4, 5]).unwrap(),
                FundQuery::lt("initialinvestment", 100001).unwrap(),
                FundQuery::lt("annualreturnnavy1categoryrank", 50).unwrap(),
                FundQuery::eq("exchange", "NAS").unwrap(),
            ]).unwrap(),
        }));

        m.insert("solid_midcap_growth_funds", PredefinedQuery::Fund(ScreenerDetails {
            sort_field: "fundnetassets", sort_type: "DESC", count: None, offset: None,
            query: FundQuery::and(vec![
                FundQuery::eq("categoryname", "Mid-Cap Growth").unwrap(),
                FundQuery::is_in("performanceratingoverall", vec![4, 5]).unwrap(),
                FundQuery::lt("initialinvestment", 100001).unwrap(),
                FundQuery::lt("annualreturnnavy1categoryrank", 50).unwrap(),
                FundQuery::eq("exchange", "NAS").unwrap(),
            ]).unwrap(),
        }));

        m.insert("top_mutual_funds", PredefinedQuery::Fund(ScreenerDetails {
            sort_field: "percentchange", sort_type: "DESC", count: None, offset: None,
            query: FundQuery::and(vec![
                FundQuery::gt("intradayprice", 15).unwrap(),
                FundQuery::is_in("performanceratingoverall", vec![4, 5]).unwrap(),
                FundQuery::gt("initialinvestment", 1000).unwrap(),
                FundQuery::eq("exchange", "NAS").unwrap(),
            ]).unwrap(),
        }));

        m
    };
}

// ### Example Use

// You would import and use the `PREDEFINED_SCREENER_QUERIES` map like this:

/*
```rust
// In your main.rs or another module
mod query;
mod predefined;

use predefined::PREDEFINED_SCREENER_QUERIES;

fn main() {
    // Get a specific predefined screener by name
    let screener_name = "undervalued_growth_stocks";
    if let Some(screener_details) = PREDEFINED_SCREENER_QUERIES.get(screener_name) {
        // Serialize the details to a JSON string
        let json_output = serde_json::to_string_pretty(&screener_details).unwrap();

        println!("Details for '{}':\n{}", screener_name, json_output);
    } else {
        println!("Screener '{}' not found.", screener_name);
    }
}
```
*/
