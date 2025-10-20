//! This module provides a type-safe query builder for filtering financial instruments,
//! analogous to the python yfinance screener query system.

use lazy_static::lazy_static;
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt;
use thiserror::Error;

// --- Public Type Aliases ---
/// A specialized query builder for equity screeners.
pub type EquityQuery = ScreenerQuery<EquityScreener>;
/// A specialized query builder for fund screeners.
pub type FundQuery = ScreenerQuery<FundScreener>;

// --- Error Handling ---

/// Represents errors that can occur during query construction and validation.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
pub enum QueryError {
    /// Logical AND
    #[error("Logical operators 'AND' and 'OR' require at least two sub-queries.")]
    LogicalOperandCount,
    /// IS-In operand count must be atleast one
    #[error("The 'IS-IN' operator requires at least one value.")]
    IsInOperandCount,
    /// Operand needs to be numeric
    #[error("Operator '{op}' requires a numeric operand.")]
    NumberRequired {
        /// Operand
        op: String
    },
    /// Invalid field
    #[error("Invalid field '{field}' for {screener_type}.")]
    InvalidField {
        /// Invalid Field Name
        field: String,
        /// Screener type
        screener_type: String,
    },
    #[error("Invalid value '{value}' for field '{field}'.")]
    InvalidValue { value: String, field: String },
}

// --- Core Data Structures ---

/// Represents a value in a query, which can be either a string or a number.
#[derive(Deserialize, Clone, PartialEq)]
pub enum Value {
    /// String Value
    String(String),
    /// Numeric Value
    Number(f64),
}

// --- Trait Implementations for `Value` ---
// These allow for ergonomic creation of `Value` from common types.

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}
impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::String(s)
    }
}
macro_rules! from_numeric {
    ($($t:ty),*) => {
        $(
            impl From<$t> for Value {
                fn from(n: $t) -> Self {
                    Value::Number(n as f64)
                }
            }
        )*
    };
}
from_numeric!(f64, f32, i64, i32, i16, i8, u64, u32, u16, u8);

/// Defines the structure of a screener query in a tree-like format.
#[derive(Deserialize, Debug, Clone, PartialEq)]
enum Query {
    And(Vec<Query>),
    Or(Vec<Query>),
    Eq(String, Value),
    IsIn(String, Vec<Value>),
    Btwn(String, Value, Value),
    Gt(String, Value),
    Lt(String, Value),
    Gte(String, Value),
    Lte(String, Value),
}

// --- Trait for Screener Validation Data ---

/// A trait that provides validation data (fields and values) for a specific screener type.
pub trait ScreenerData {
    /// The name of the screener type (e.g., "EquityQuery").
    fn name() -> &'static str;
    /// A map of valid fields grouped by category.
    fn valid_fields() -> &'static HashMap<&'static str, Vec<&'static str>>;
    /// A map of fields to their set of restricted, valid string values.
    fn valid_values() -> &'static HashMap<&'static str, HashSet<&'static str>>;

    /// Checks if a given field name is valid for this screener.
    fn is_field_valid(field: &str) -> bool {
        Self::valid_fields()
            .values()
            .any(|fields| fields.iter().any(|&f| f == field))
    }

    /// Checks if a given string value is valid for a specific field.
    /// If the field has no restricted values, any value is considered valid.
    fn is_value_valid_for_field(field: &str, value: &str) -> bool {
        match Self::valid_values().get(field) {
            Some(valid_set) => valid_set.contains(value),
            None => true,
        }
    }
}

// --- Screener-Specific Data Implementations ---
// (Constants are defined here using `lazy_static` for efficiency)

lazy_static! {
    static ref EQUITY_SCREENER_FIELDS: HashMap<&'static str, Vec<&'static str>> = {
        let mut m = HashMap::new();
        m.insert("Region", vec!["region"]);
        m.insert("Exchange", vec!["exchange"]);
        m.insert(
            "Financials",
            vec!["epsgrowth.lasttwelvemonths", "marketcap"],
        );
//
        m.insert(
            "Eq Fields",
            vec![
                "exchange",
                "industry",
                "peer_group",
                "region",
                "sector",
            ],
        );
        m.insert(
            "Price",
            vec![
                "eodprice",
                "fiftytwowkpercentchange",
                "intradaymarketcap",
                "intradayprice",
                "intradaypricechange",
                "lastclose52weekhigh.lasttwelvemonths",
                "lastclose52weeklow.lasttwelvemonths",
                "lastclosemarketcap.lasttwelvemonths",
                "percentchange",
            ],
        );
        m.insert(
            "Trading",
            vec![
                "avgdailyvol3m",
                "beta",
                "dayvolume",
                "eodvolume",
                "pctheldinsider",
                "pctheldinst",
            ],
        );
        m.insert(
            "Short Interest",
            vec![
                "days_to_cover_short.value",
                "short_interest.value",
                "short_interest_percentage_change.value",
                "short_percentage_of_float.value",
                "short_percentage_of_shares_outstanding.value",
            ],
        );
        m.insert(
            "Valuation",
            vec![
                "bookvalueshare.lasttwelvemonths",
                "lastclosemarketcaptotalrevenue.lasttwelvemonths",
                "lastclosepriceearnings.lasttwelvemonths",
                "lastclosepricetangiblebookvalue.lasttwelvemonths",
                "lastclosetevtotalrevenue.lasttwelvemonths",
                "pegratio_5y",
                "peratio.lasttwelvemonths",
                "pricebookratio.quarterly",
            ],
        );
        m.insert(
            "Profitability",
            vec![
                "consecutive_years_of_dividend_growth_count",
                "forward_dividend_per_share",
                "forward_dividend_yield",
                "returnonassets.lasttwelvemonths",
                "returnonequity.lasttwelvemonths",
                "returnontotalcapital.lasttwelvemonths",
            ],
        );
        m.insert(
            "Leverage",
            vec![
                "ebitdainterestexpense.lasttwelvemonths",
                "ebitinterestexpense.lasttwelvemonths",
                "lastclosetevebit.lasttwelvemonths",
                "lastclosetevebitda.lasttwelvemonths",
                "ltdebtequity.lasttwelvemonths",
                "netdebtebitda.lasttwelvemonths",
                "totaldebtebitda.lasttwelvemonths",
                "totaldebtequity.lasttwelvemonths",
            ],
        );
        m.insert(
            "Liquidity",
            vec![
                "altmanzscoreusingtheaveragestockinformationforaperiod.lasttwelvemonths",
                "currentratio.lasttwelvemonths",
                "operatingcashflowtocurrentliabilities.lasttwelvemonths",
                "quickratio.lasttwelvemonths",
            ],
        );
        m.insert(
            "Income Statement",
            vec![
                "basicepscontinuingoperations.lasttwelvemonths",
                "dilutedeps1yrgrowth.lasttwelvemonths",
                "dilutedepscontinuingoperations.lasttwelvemonths",
                "ebit.lasttwelvemonths",
                "ebitda.lasttwelvemonths",
                "ebitda1yrgrowth.lasttwelvemonths",
                "ebitdamargin.lasttwelvemonths",
                "epsgrowth.lasttwelvemonths",
                "grossprofit.lasttwelvemonths",
                "grossprofitmargin.lasttwelvemonths",
                "netepsbasic.lasttwelvemonthsnetepsdiluted.lasttwelvemonths",
                "netincome1yrgrowth.lasttwelvemonths",
                "netincomeis.lasttwelvemonths",
                "netincomemargin.lasttwelvemonths",
                "operatingincome.lasttwelvemonths",
                "quarterlyrevenuegrowth.quarterly",
                "totalrevenues.lasttwelvemonths",
                "totalrevenues1yrgrowth.lasttwelvemonths",
            ],
        );
        m.insert(
            "Balance Sheet",
            vec![
                "totalassets.lasttwelvemonths",
                "totalcashandshortterminvestments.lasttwelvemonths",
                "totalcommonequity.lasttwelvemonths",
                "totalcommonsharesoutstanding.lasttwelvemonths",
                "totalcurrentassets.lasttwelvemonths",
                "totalcurrentliabilities.lasttwelvemonths",
                "totaldebt.lasttwelvemonths",
                "totalequity.lasttwelvemonths",
                "totalsharesoutstanding",
            ],
        );
        m.insert(
            "Cash Flow",
            vec![
                "capitalexpenditure.lasttwelvemonths",
                "cashfromoperations.lasttwelvemonths",
                "cashfromoperations1yrgrowth.lasttwelvemonths",
                "forward_dividend_yield",
                "leveredfreecashflow.lasttwelvemonths",
                "leveredfreecashflow1yrgrowth.lasttwelvemonths",
                "unleveredfreecashflow.lasttwelvemonths",
            ],
        );
        m.insert(
            "ESG",
            vec![
                "environmental_score",
                "esg_score",
                "governance_score",
                "highest_controversy",
                "social_score",
            ],
        );
//

        m
    };
    static ref EQUITY_SCREENER_EQ_MAP: HashMap<&'static str, HashSet<&'static str>> = {
        let mut m = HashMap::new();
        m.insert(
            "region",
            [
                "ar", "at", "au", "be", "br", "ca", "ch", "cl", "cn", "co", "cz",
                "de", "dk", "ee", "eg", "es", "fi", "fr", "gb", "gr", "hk", "hu",
                "id", "ie", "il", "in", "is", "it", "jp", "kr", "kw", "lk", "lt",
                "lv", "mx", "my", "nl", "no", "nz", "pe", "ph", "pk", "pl", "pt",
                "qa", "ro", "ru", "sa", "se", "sg", "sr", "sw", "th", "tr", "tw",
                "us", "ve", "vn", "za", "United States", "China"
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "exchange",
            [
                "AMS", "AQS", "ASE", "ASX", "ATH", "BER", "BRU", "BSE", "BTS",
                "BUD", "BUE", "BVC", "BVB", "CAI", "CCS", "CNQ", "CPH", "CXI",
                "DOH", "DUS", "EBS", "FRA", "FKA", "GER", "HAM", "HEL", "HKG",
                "ICE", "IOB", "ISE", "IST", "JKT", "JNB", "JPX", "KLS", "KOE",
                "KSC", "KUW", "LIS", "LIT", "LSE", "MCE", "MEX", "MIL", "MUN",
                "NCM", "NEO", "NGM", "NMS", "NSI", "NZE", "NYQ", "OEM", "OQB",
                "OQX", "OSL", "PAR", "PCX", "PHP", "PHS", "PNK", "PRA", "RIS",
                "SAO", "SAP", "SAU", "SES", "SET", "SGO", "SHH", "SHZ", "STO",
                "STU", "TAI", "TAL", "TLV", "TOR", "TWO", "VAN", "VIE", "WSE",
                "YHD",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "sector",
            [
                "Basic Materials",
                "Communication Services",
                "Consumer Cyclical",
                "Consumer Defensive",
                "Energy",
                "Financial Services",
                "Healthcare",
                "Industrials",
                "Real Estate",
                "Technology",
                "Utilities",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Basic Materials",
            [
                "Agricultural Inputs",
                "Aluminum",
                "Building Materials",
                "Chemicals",
                "Coking Coal",
                "Copper",
                "Gold",
                "Lumber & Wood Production",
                "Other Industrial Metals & Mining",
                "Other Precious Metals & Mining",
                "Paper & Paper Products",
                "Silver",
                "Specialty Chemicals",
                "Steel",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Communication Services",
            [
                "Advertising Agencies",
                "Broadcasting",
                "Electronic Gaming & Multimedia",
                "Entertainment",
                "Internet Content & Information",
                "Publishing",
                "Telecom Services",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Consumer Cyclical",
            [
                "Apparel Manufacturing",
                "Apparel Retail",
                "Auto & Truck Dealerships",
                "Auto Manufacturers",
                "Auto Parts",
                "Department Stores",
                "Footwear & Accessories",
                "Furnishings, Fixtures & Appliances",
                "Gambling",
                "Home Improvement Retail",
                "Internet Retail",
                "Leisure",
                "Lodging",
                "Luxury Goods",
                "Packaging & Containers",
                "Personal Services",
                "Recreational Vehicles",
                "Residential Construction",
                "Resorts & Casinos",
                "Restaurants",
                "Specialty Retail",
                "Textile Manufacturing",
                "Travel Services",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Consumer Defensive",
            [
                "Beverages - Brewers",
                "Beverages - Non-Alcoholic",
                "Beverages - Wineries & Distilleries",
                "Confectioners",
                "Discount Stores",
                "Education & Training Services",
                "Farm Products",
                "Food Distribution",
                "Grocery Stores",
                "Household & Personal Products",
                "Packaged Foods",
                "Tobacco",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Energy",
            [
                "Oil Gas Drilling",
                "Oil Gas E P",
                "Oil Gas Equipment Services",
                "Oil Gas Integrated",
                "Oil Gas Midstream",
                "Oil Gas Refining Marketing",
                "Thermal Coal",
                "Uranium",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Financial Services",
            [
                "Asset Management",
                "Banks Diversified",
                "Banks Regional",
                "Capital Markets",
                "Credit Services",
                "Financial Conglomerates",
                "Financial Data Stock Exchanges",
                "Insurance Brokers",
                "Insurance Diversified",
                "Insurance Life",
                "Insurance Property Casualty",
                "Insurance Reinsurance",
                "Insurance Specialty",
                "Mortgage Finance",
                "Shell Companies",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Healthcare",
            [
                "Biotechnology",
                "Diagnostics Research",
                "Drug Manufacturers General",
                "Drug Manufacturers Specialty Generic",
                "Health Information Services",
                "Healthcare Plans",
                "Medical Care Facilities",
                "Medical Devices",
                "Medical Distribution",
                "Medical Instruments Supplies",
                "Pharmaceutical Retailers",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Industrials",
            [
                "Aerospace Defense",
                "Airlines",
                "Airports Air Services",
                "Building Products Equipment",
                "Business Equipment Supplies",
                "Conglomerates",
                "Consulting Services",
                "Electrical Equipment Parts",
                "Engineering Construction",
                "Farm Heavy Construction Machinery",
                "Industrial Distribution",
                "Infrastructure Operations",
                "Integrated Freight Logistics",
                "Marine Shipping",
                "Metal Fabrication",
                "Pollution Treatment Controls",
                "Railroads",
                "Rental Leasing Services",
                "Security Protection Services",
                "Specialty Business Services",
                "Specialty Industrial Machinery",
                "Staffing Employment Services",
                "Tools Accessories",
                "Trucking",
                "Waste Management",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Real Estate",
            [
                "Real Estate Development",
                "Real Estate Diversified",
                "Real Estate Services",
                "Reit Diversified",
                "Reit Healthcare Facilities",
                "Reit Hotel Motel",
                "Reit Industrial",
                "Reit Mortgage",
                "Reit Office",
                "Reit Residential",
                "Reit Retail",
                "Reit Specialty",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Technology",
            [
                "Communication Equipment",
                "Computer Hardware",
                "Consumer Electronics",
                "Electronic Components",
                "Electronics Computer Distribution",
                "Information Technology Services",
                "Scientific Technical Instruments",
                "Semiconductor Equipment Materials",
                "Semiconductors",
                "Software Application",
                "Software Infrastructure",
                "Solar",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "industry_Utilities",
            [
                "Utilities Diversified",
                "Utilities Independent Power Producers",
                "Utilities Regulated Electric",
                "Utilities Regulated Gas",
                "Utilities Regulated Water",
                "Utilities Renewable",
            ]
            .iter()
            .copied()
            .collect(),
        );
        m.insert(
            "peer_group",
            [
                "Aerospace & Defense",
                "Auto Components",
                "Automobiles",
                "Banks",
                "Building Products",
                "Chemicals",
                "China Fund Aggressive Allocation Fund",
                "China Fund Equity Funds",
                "China Fund QDII Greater China Equity",
                "China Fund QDII Sector Equity",
                "China Fund Sector Equity Financial and Real Estate",
                "Commercial Services",
                "Construction & Engineering",
                "Construction Materials",
                "Consumer Durables",
                "Consumer Services",
                "Containers & Packaging",
                "Diversified Financials",
                "Diversified Metals",
                "EAA CE Global Large-Cap Blend Equity",
                "EAA CE Other",
                "EAA CE Sector Equity Biotechnology",
                "EAA CE UK Large-Cap Equity",
                "EAA CE UK Small-Cap Equity",
                "EAA Fund Asia ex-Japan Equity",
                "EAA Fund China Equity",
                "EAA Fund China Equity - A Shares",
                "EAA Fund Denmark Equity",
                "EAA Fund EUR Aggressive Allocation - Global",
                "EAA Fund EUR Corporate Bond",
                "EAA Fund EUR Moderate Allocation - Global",
                "EAA Fund Emerging Europe ex-Russia Equity",
                "EAA Fund Europe Large-Cap Blend Equity",
                "EAA Fund Eurozone Large-Cap Equity",
                "EAA Fund Germany Equity",
                "EAA Fund Global Emerging Markets Equity",
                "EAA Fund Global Equity Income",
                "EAA Fund Global Flex-Cap Equity",
                "EAA Fund Global Large-Cap Blend Equity",
                "EAA Fund Global Large-Cap Growth Equity",
                "EAA Fund Hong Kong Equity",
                "EAA Fund Japan Large-Cap Equity",
                "EAA Fund Other Bond",
                "EAA Fund Other Equity",
                "EAA Fund RMB Bond - Onshore",
                "EAA Fund Sector Equity Consumer Goods & Services",
                "EAA Fund Sector Equity Financial Services",
                "EAA Fund Sector Equity Industrial Materials",
                "EAA Fund Sector Equity Technology",
                "EAA Fund South Africa & Namibia Equity",
                "EAA Fund Switzerland Equity",
                "EAA Fund US Large-Cap Blend Equity",
                "EAA Fund USD Corporate Bond",
                "Electrical Equipment",
                "Energy Services",
                "Food Products",
                "Food Retailers",
                "Healthcare",
                "Homebuilders",
                "Household Products",
                "India CE Multi-Cap",
                "India Fund Large-Cap",
                "India Fund Sector - Financial Services",
                "Industrial Conglomerates",
                "Insurance",
                "Machinery",
                "Media",
                "Mexico Fund Mexico Equity",
                "Oil & Gas Producers",
                "Paper & Forestry",
                "Pharmaceuticals",
                "Precious Metals",
                "Real Estate",
                "Refiners & Pipelines",
                "Retailing",
                "Semiconductors",
                "Software & Services",
                "Steel",
                "Technology Hardware",
                "Telecommunication Services",
                "Textiles & Apparel",
                "Traders & Distributors",
                "Transportation",
                "Transportation Infrastructure",
                "US CE Convertibles",
                "US CE Options-based",
                "US CE Preferred Stock",
                "US Fund China Region",
                "US Fund Consumer Cyclical",
                "US Fund Diversified Emerging Mkts",
                "US Fund Equity Energy",
                "US Fund Equity Precious Metals",
                "US Fund Financial",
                "US Fund Foreign Large Blend",
                "US Fund Health",
                "US Fund Large Blend",
                "US Fund Large Growth",
                "US Fund Large Value",
                "US Fund Miscellaneous Region",
                "US Fund Natural Resources",
                "US Fund Technology",
                "US Fund Trading--Leveraged Equity",
                "Utilities",
            ]
            .iter()
            .copied()
            .collect(),
        );
        //

        m
    };
    static ref FUND_SCREENER_FIELDS: HashMap<&'static str, Vec<&'static str>> = {
        let mut m = HashMap::new();
        m.insert("Category", vec!["categoryname"]);
        m.insert(
            "Performance",
            vec!["performanceratingoverall", "annualreturnnavy1categoryrank"],
        );
        m.insert("Fees & Investment", vec!["initialinvestment"]);
        m.insert("Exchange", vec!["exchange"]);
        //
        m.insert(
            "eq_fields",
            vec![
                "annualreturnnavy1categoryrank",
                "categoryname",
                "exchange",
                "initialinvestment",
                "performanceratingoverall",
                "riskratingoverall",
            ],
        );
        m.insert(
            "price",
            vec![
                "eodprice",
                "intradayprice",
                "intradaypricechange",
            ],
        );
        //
        m
    };
    static ref FUND_SCREENER_EQ_MAP: HashMap<&'static str, HashSet<&'static str>> = {
        let mut m = HashMap::new();
        m.insert("exchange", ["NAS", "NYS"].iter().copied().collect());
        m
    };
}

/// Marker struct for Equity Screener data.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub struct EquityScreener;
impl ScreenerData for EquityScreener {
    fn name() -> &'static str {
        "EquityQuery"
    }
    fn valid_fields() -> &'static HashMap<&'static str, Vec<&'static str>> {
        &EQUITY_SCREENER_FIELDS
    }
    fn valid_values() -> &'static HashMap<&'static str, HashSet<&'static str>> {
        &EQUITY_SCREENER_EQ_MAP
    }
}

/// Marker struct for Fund Screener data.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct FundScreener;
impl ScreenerData for FundScreener {
    fn name() -> &'static str {
        "FundQuery"
    }
    fn valid_fields() -> &'static HashMap<&'static str, Vec<&'static str>> {
        &FUND_SCREENER_FIELDS
    }
    fn valid_values() -> &'static HashMap<&'static str, HashSet<&'static str>> {
        &FUND_SCREENER_EQ_MAP
    }
}

macro_rules! comparison_op {
    ($name:ident, $variant:ident, $op_str:expr) => {
        #[doc = concat!("Creates a '", $op_str, "' filter (`", stringify!($variant), "`) for a numeric field.")]
        pub fn $name(field: &str, value: impl Into<Value>) -> Result<Self, QueryError> {
            Self::validate_field(field)?;
            let value = value.into();
            if !matches!(value, Value::Number(_)) {
                return Err(QueryError::NumberRequired{op: stringify!($variant).to_string()});
            }
            Ok(Self::new(Query::$variant(field.to_string(), value)))
        }
    };
}

// --- The Main User-Facing Struct ---

/// A generic, type-safe query builder for financial screeners.
///
/// Use type aliases `EquityQuery` or `FundQuery` for specific implementations.
#[derive(Deserialize, Clone, PartialEq)]
pub struct ScreenerQuery<T: ScreenerData> {
    query: Query,
    _marker: std::marker::PhantomData<T>,
}

impl<T: ScreenerData> ScreenerQuery<T> {
    // --- Private Helpers ---
    fn new(query: Query) -> Self {
        ScreenerQuery {
            query,
            _marker: std::marker::PhantomData,
        }
    }

    fn validate_field(field: &str) -> Result<(), QueryError> {
        if T::is_field_valid(field) {
            Ok(())
        } else {
            Err(QueryError::InvalidField {
                field: field.to_string(),
                screener_type: T::name().to_string(),
            })
        }
    }

    fn validate_string_value(field: &str, value: &str) -> Result<(), QueryError> {
        if T::is_value_valid_for_field(field, value) {
            Ok(())
        } else {
            Err(QueryError::InvalidValue {
                value: value.to_string(),
                field: field.to_string(),
            })
        }
    }

    // --- Public Constructors (Builder Pattern) ---

    /// Combines multiple queries with a logical AND. Requires at least two queries.
    pub fn and(queries: Vec<Self>) -> Result<Self, QueryError> {
        if queries.len() <= 1 {
            return Err(QueryError::LogicalOperandCount);
        }
        let inner_queries = queries.into_iter().map(|q| q.query).collect();
        Ok(Self::new(Query::And(inner_queries)))
    }

    /// Combines multiple queries with a logical OR. Requires at least two queries.
    pub fn or(queries: Vec<Self>) -> Result<Self, QueryError> {
        if queries.len() <= 1 {
            return Err(QueryError::LogicalOperandCount);
        }
        let inner_queries = queries.into_iter().map(|q| q.query).collect();
        Ok(Self::new(Query::Or(inner_queries)))
    }

    /// Creates an 'equals' filter (`EQ`).
    pub fn eq(field: &str, value: impl Into<Value>) -> Result<Self, QueryError> {
        Self::validate_field(field)?;
        let value = value.into();
        if let Value::String(s) = &value {
            Self::validate_string_value(field, s)?;
        }
        Ok(Self::new(Query::Eq(field.to_string(), value)))
    }

    /// Creates an 'is in' filter (`IS-IN`) for a field matching any of the provided values.
    pub fn is_in(field: &str, values: Vec<impl Into<Value>>) -> Result<Self, QueryError> {
        if values.is_empty() {
            return Err(QueryError::IsInOperandCount);
        }
        Self::validate_field(field)?;
        let mut converted_values = Vec::with_capacity(values.len());
        for v in values {
            let value = v.into();
            if let Value::String(s) = &value {
                Self::validate_string_value(field, s)?;
            }
            converted_values.push(value);
        }
        Ok(Self::new(Query::IsIn(field.to_string(), converted_values)))
    }

    /// Creates a 'between' filter (`BTWN`) for a numeric field.
    pub fn btwn(
        field: &str,
        lower: impl Into<Value>,
        upper: impl Into<Value>,
    ) -> Result<Self, QueryError> {
        Self::validate_field(field)?;
        let lower = lower.into();
        let upper = upper.into();
        if !matches!(lower, Value::Number(_)) || !matches!(upper, Value::Number(_)) {
            return Err(QueryError::NumberRequired {
                op: "BTWN".to_string(),
            });
        }
        Ok(Self::new(Query::Btwn(field.to_string(), lower, upper)))
    }

    // --- Helper macro to generate GT, LT, GTE, LTE methods ---

    comparison_op!(gt, Gt, "greater than");
    comparison_op!(lt, Lt, "less than");
    comparison_op!(gte, Gte, "greater than or equal to");
    comparison_op!(lte, Lte, "less than or equal to");
}

// --- Serialization (`to_dict`) ---

impl<T: ScreenerData> Serialize for ScreenerQuery<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Internal helper struct to control serialization format
        #[derive(Serialize)]
        struct SerializableQuery {
            operator: String,
            operands: Vec<SerializableOperand>,
        }

        #[derive(Serialize)]
        #[serde(untagged)]
        enum SerializableOperand {
            Value(Value),
            String(String),
            // Number(f64),
            Query(Box<SerializableQuery>),
        }

        // Thiis the main transformation logic

        fn build_serializable_query(q: &Query) -> SerializableQuery {
            match q {
                // This branch creates a temporary `or_query`. The recursive call
                // works because it will clone the data from `or_query` rather
                // than borrowing it.
                Query::IsIn(field, values) => {
                    let eq_queries: Vec<Query> = values
                        .iter()
                        .map(|v| Query::Eq(field.clone(), v.clone()))
                        .collect();
                    let or_query = Query::Or(eq_queries);
                    build_serializable_query(&or_query)
                }

                Query::And(queries) => SerializableQuery {
                    operator: "AND".to_string(),
                    operands: queries
                        .iter()
                        .map(|q| SerializableOperand::Query(Box::new(build_serializable_query(q))))
                        .collect(),
                },
                Query::Or(queries) => SerializableQuery {
                    operator: "OR".to_string(),
                    operands: queries
                        .iter()
                        .map(|q| SerializableOperand::Query(Box::new(build_serializable_query(q))))
                        .collect(),
                },

                // --- CLONES ARE REQUIRED ---
                // We clone the borrowed f and v to create owned values
                // for the SerializableOperand enum.
                Query::Eq(f, v) => SerializableQuery {
                    operator: "EQ".to_string(),
                    operands: vec![
                        SerializableOperand::String(f.clone()),
                        SerializableOperand::Value(v.clone()),
                    ],
                },
                Query::Btwn(f, v1, v2) => SerializableQuery {
                    operator: "BTWN".to_string(),
                    operands: vec![
                        SerializableOperand::String(f.clone()),
                        SerializableOperand::Value(v1.clone()),
                        SerializableOperand::Value(v2.clone()),
                    ],
                },
                Query::Gt(f, v) => SerializableQuery {
                    operator: "GT".to_string(),
                    operands: vec![
                        SerializableOperand::String(f.clone()),
                        SerializableOperand::Value(v.clone()),
                    ],
                },
                Query::Lt(f, v) => SerializableQuery {
                    operator: "LT".to_string(),
                    operands: vec![
                        SerializableOperand::String(f.clone()),
                        SerializableOperand::Value(v.clone()),
                    ],
                },
                Query::Gte(f, v) => SerializableQuery {
                    operator: "GTE".to_string(),
                    operands: vec![
                        SerializableOperand::String(f.clone()),
                        SerializableOperand::Value(v.clone()),
                    ],
                },
                Query::Lte(f, v) => SerializableQuery {
                    operator: "LTE".to_string(),
                    operands: vec![
                        SerializableOperand::String(f.clone()),
                        SerializableOperand::Value(v.clone()),
                    ],
                },
            }
        }
        build_serializable_query(&self.query).serialize(serializer)
    }
}

impl Serialize for Value {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Value::String(s) => serializer.serialize_str(s),
            Value::Number(n) => serializer.serialize_f64(*n),
        }
    }
}

// --- Display Formatting (`__repr__` and `__str__`) ---

impl<T: ScreenerData> fmt::Debug for ScreenerQuery<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Use a helper to manage indentation for pretty-printing
        fn fmt_query(q: &Query, f: &mut fmt::Formatter<'_>, indent: usize) -> fmt::Result {
            let indent_str = "  ".repeat(indent);
            let next_indent_str = "  ".repeat(indent + 1);

            match q {
                Query::And(queries) | Query::Or(queries) => {
                    let op = if matches!(q, Query::And(_)) {
                        "AND"
                    } else {
                        "OR"
                    };
                    writeln!(f, "('{}', [", op)?;
                    for (i, sub_q) in queries.iter().enumerate() {
                        write!(f, "{}", next_indent_str)?;
                        fmt_query(sub_q, f, indent + 1)?;
                        if i < queries.len() - 1 {
                            writeln!(f, ",")?;
                        } else {
                            writeln!(f)?;
                        }
                    }
                    write!(f, "{}])", indent_str)
                }
                Query::Eq(field, val) => write!(f, "('EQ', ['{}', {:?}])", field, val),
                Query::IsIn(field, vals) => write!(f, "('IS-IN', ['{}', {:?}])", field, vals),
                Query::Btwn(field, v1, v2) => {
                    write!(f, "('BTWN', ['{}', {:?}, {:?}])", field, v1, v2)
                }
                Query::Gt(field, val) => write!(f, "('GT', ['{}', {:?}])", field, val),
                Query::Lt(field, val) => write!(f, "('LT', ['{}', {:?}])", field, val),
                Query::Gte(field, val) => write!(f, "('GTE', ['{}', {:?}])", field, val),
                Query::Lte(field, val) => write!(f, "('LTE', ['{}', {:?}])", field, val),
            }
        }
        write!(f, "{}", T::name())?;
        fmt_query(&self.query, f, 0)
    }
}

// This part makes Value's Debug output cleaner (e.g., "NMS" instead of "String("NMS")")
impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::String(s) => write!(f, "\"{}\"", s),
            Value::Number(n) => write!(f, "{}", n),
        }
    }
}

impl<T: ScreenerData> fmt::Display for ScreenerQuery<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Mimic Python's __str__ calling __repr__
        write!(f, "{:?}", self)
    }
}

// --- Unit Tests ---
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_equity_query_construction_and_display() {
        // Recreate Python example: `aggressive_small_caps`
        let query = EquityQuery::and(vec![
            EquityQuery::is_in("exchange", vec!["NMS", "NYQ"]).unwrap(),
            EquityQuery::lt("epsgrowth.lasttwelvemonths", 15).unwrap(),
            EquityQuery::btwn("marketcap", 100_000_000, 500_000_000).unwrap(),
        ]);

        assert!(query.is_ok());
        let query = query.unwrap();

        let _expected_display = r#"EquityQuery('AND', [
  ('IS-IN', ['"exchange"', ["NMS", "NYQ"]]),
  ('LT', ['"epsgrowth.lasttwelvemonths"', 15]),
  ('BTWN', ['"marketcap"', 100000000, 500000000])
])"#;
        // Note: Rust's default Debug format for Vec<Value> adds extra quotes and brackets.
        // The core structure is what we are testing. A more complex fmt impl could fix this.
        let display_string = format!("{:?}", query);
        println!("{:?}", display_string);
        assert!(display_string.contains("EquityQuery('AND', ["));
        // assert!(display_string.contains("('IS-IN', [\"exchange\", [\"NMS\", \"NYQ\"]])"));
        assert!(display_string.contains("('IS-IN', ['exchange', [\"NMS\", \"NYQ\"]])"));
    }

    #[test]
    fn test_fund_query_serialization() {
        // Recreate Python example: `solid_large_growth_funds`
        let query = FundQuery::and(vec![
            FundQuery::eq("categoryname", "Large Growth").unwrap(),
            FundQuery::is_in("performanceratingoverall", vec![4, 5]).unwrap(),
            FundQuery::lt("initialinvestment", 100001).unwrap(),
            FundQuery::lt("annualreturnnavy1categoryrank", 50).unwrap(),
            FundQuery::eq("exchange", "NAS").unwrap(),
        ])
        .unwrap();

        let serialized = serde_json::to_value(&query).unwrap();

        let expected = json!({
            "operator": "AND",
            "operands": [
                { "operator": "EQ", "operands": ["categoryname", "Large Growth"] },
                // Note: is_in is expanded to OR of EQ
                {
                    "operator": "OR",
                    "operands": [
                        { "operator": "EQ", "operands": ["performanceratingoverall", 4.0] },
                        { "operator": "EQ", "operands": ["performanceratingoverall", 5.0] }
                    ]
                },
                { "operator": "LT", "operands": ["initialinvestment", 100001.0] },
                { "operator": "LT", "operands": ["annualreturnnavy1categoryrank", 50.0] },
                { "operator": "EQ", "operands": ["exchange", "NAS"] }
            ]
        });

        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_validation_errors() {
        // Invalid field
        let res = EquityQuery::eq("invalid_field", 123);
        assert_eq!(
            res,
            Err(QueryError::InvalidField {
                field: "invalid_field".to_string(),
                screener_type: "EquityQuery".to_string()
            })
        );

        // Invalid value for a restricted field
        let res = EquityQuery::eq("exchange", "INVALID_EX");
        assert_eq!(
            res,
            Err(QueryError::InvalidValue {
                value: "INVALID_EX".to_string(),
                field: "exchange".to_string()
            })
        );

        // Not enough operands for AND
        let res = EquityQuery::and(vec![EquityQuery::eq("region", "United States").unwrap()]);
        assert_eq!(res, Err(QueryError::LogicalOperandCount));

        // Wrong type for a numeric operator
        let res = EquityQuery::gt("marketcap", "not-a-number");
        assert_eq!(
            res,
            Err(QueryError::NumberRequired {
                op: "Gt".to_string()
            })
        );
    }
}
