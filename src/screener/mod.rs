use serde::Deserialize;
use serde::Serialize;
use url::Url;

use crate::core::client::CacheMode;
use crate::core::client::RetryConfig;
use crate::{YfClient, YfError};

use const_format::concatcp;

pub mod query;
pub mod predefined;

/// Base URL for the Yahoo Screener API.
pub const DEFAULT_BASE_SCREENER: &str =
    "https://query1.finance.yahoo.com/v1/finance/screener/";

/// Base URL for the Yahoo Screener API.
pub const DEFAULT_PREDEFINED_SCREENER: &str =
	concatcp!(DEFAULT_BASE_SCREENER, "predefined/saved");


#[derive(Deserialize, Debug)]
struct YfResult {
    result: Vec<V1ScreenEnvelope>,
}

#[derive(Deserialize, Debug)]
struct YfFinance {
    finance: YfResult,
}

fn parse_screen_body(body: &str) -> Result<ScreenResponse, YfError> {
    let top : YfFinance = serde_json::from_str(body).map_err(YfError::Json)?;
    let env = top.finance.result[0].clone();
    let count = env.count.and_then(|c| u32::try_from(c).ok());
    let quotes = env.quotes.unwrap_or_default();

    let out = quotes
        .into_iter()
        .map(|q| SearchQuote {
            symbol: q.symbol.unwrap_or_default(),
            shortname: q.shortname,
            longname: q.longname,
            quote_type: q.quote_type,
            exchange: q.exchange,
            exch_disp: q.exch_disp,
            type_disp: q.type_disp,
            change_percent: q.change_percent,
        })
        .collect();

    Ok(ScreenResponse { count, quotes: out })
    // Ok(ScreenResponse { count, quotes: vec![] })
}

/* ---------------- Public API ---------------- */

/// Searches for symbols matching a query.
///
/// # Errors
///
/// Returns `YfError` if the network request fails or the response cannot be parsed.
pub async fn screen(client: &YfClient, query: &str) -> Result<ScreenResponse, YfError> {
    ScreenBuilder::new(client, query).fetch().await
}

/// A builder for searching for tickers and other assets on Yahoo Finance.
#[derive(Debug)]
pub struct ScreenBuilder {
    client: YfClient,
    base: Url,
    query: String,
    quotes_count: Option<u32>,
    lang: Option<String>,
    region: Option<String>,
    cache_mode: CacheMode,
    retry_override: Option<RetryConfig>,
    is_predefined: bool,
}

impl ScreenBuilder {
    /// Creates a new `SearchBuilder` for a given search query.
    ///
    /// # Panics
    ///
    /// This function will panic if the hardcoded `DEFAULT_BASE_SCREENER` constant
    /// is not a valid URL. This indicates a bug within the crate itself.
    pub fn new(client: &YfClient, query: impl Into<String>) -> Self {
        let mut url = DEFAULT_PREDEFINED_SCREENER;
        let mut predefined = true;

        let q = query.into();
	    if SCREENER_PREDEFINED_QUERIES.contains(&&*q) == false {
            eprintln!("Not a predefined query");
            url = DEFAULT_BASE_SCREENER;
            predefined = false;
	    }

        Self {
            client: client.clone(),
            // base: Url::parse(DEFAULT_PREDEFINED_SCREENER).unwrap(),
            base: Url::parse(url).unwrap(),
            query: q, //query.into(),
            quotes_count: Some(25),
            lang: None,
            region: None,
            cache_mode: CacheMode::Use,
            retry_override: None,
            is_predefined: predefined,
        }
    }
    /// Sets the cache mode for this specific API call.
    #[must_use]
    pub const fn cache_mode(mut self, mode: CacheMode) -> Self {
        self.cache_mode = mode;
        self
    }

    /// Overrides the default retry policy for this specific API call.
    #[must_use]
    pub fn retry_policy(mut self, cfg: Option<RetryConfig>) -> Self {
        self.retry_override = cfg;
        self
    }

    /// (For testing) Overrides the base URL for the search API.
    #[must_use]
    pub fn screen_base(mut self, base: Url) -> Self {
        self.base = base;
        self
    }

    /// Sets the maximum number of quote results to return.
    #[must_use]
    pub const fn quotes_count(mut self, n: u32) -> Self {
        self.quotes_count = Some(n);
        self
    }

    /// Sets the language for the search results.
    #[must_use]
    pub fn lang(mut self, s: impl Into<String>) -> Self {
        self.lang = Some(s.into());
        self
    }

    /// Sets the region for the search results.
    #[must_use]
    pub fn region(mut self, s: impl Into<String>) -> Self {
        self.region = Some(s.into());
        self
    }

    /// Executes the search request.
    ///
    /// # Errors
    ///
    /// This method will return an error if the network request fails, the API returns a
    /// non-successful status code, or the response body cannot be parsed as a valid search result.
    #[allow(clippy::too_many_lines)]
    pub async fn fetch(self) -> Result<ScreenResponse, crate::core::YfError> {
        let mut url = self.base.clone();
/*
        if self.is_predefined == false {
            let req = self.client.http().clone().post(url.clone()).json(&self.query);
            let resp = self.client.send_with_retry(req, self.retry_override.as_ref()).await?;
            if !resp.status().is_success() {
                let code = resp.status().as_u16();
                let url_s = resp.url().to_string();
                return Err(match code {
                    404 => YfError::NotFound { url: url_s },
                    429 => YfError::RateLimited { url: url_s },
                    500..=599 => YfError::ServerError {
                    status: code,
                    url: url_s,
                    },
                    _ => YfError::Status {
                        status: code,
                        url: url_s,
                    },
                });
            }
            let body = crate::core::net::get_text(resp, "search_v1", &self.query, "json").await?;
            if self.cache_mode != CacheMode::Bypass {
                self.client.cache_put(&url, &body, None).await;
            }

        // if isinstance(post_query['query'], EqyQy):
        //     post_query['quoteType'] = 'EQUITY'
        // elif isinstance(post_query['query'], FndQy):
        //     post_query['quoteType'] = 'MUTUALFUND'
        // post_query['query'] = post_query['query'].to_dict()

            return parse_screen_body(&body);

        }
*/
        Self::append_query_params(
            &mut url,
            &self.query,
            self.quotes_count,
            self.lang.as_deref(),
            self.region.as_deref(),
        );

        if self.cache_mode == CacheMode::Use
            && let Some(body) = self.client.cache_get(&url).await
        {
            return parse_screen_body(&body);
        }
        let http = self.client.http().clone();
        let mut resp = self
            .client
            .send_with_retry(
                http.get(url.clone()).header("accept", "application/json"),
                self.retry_override.as_ref(),
            )
            .await?;

        if !resp.status().is_success() {
            let code = resp.status().as_u16();

            if code == 401 || code == 403 {
                self.client.ensure_credentials().await?;
                let crumb = self
                    .client
                    .crumb()
                    .await
                    .ok_or_else(|| crate::core::YfError::Auth("Crumb is not set".into()))?;

                let mut url2 = self.base.clone();
                Self::append_query_params(
                    &mut url2,
                    &self.query,
                    self.quotes_count,
                    self.lang.as_deref(),
                    self.region.as_deref(),
                );
                url2.query_pairs_mut().append_pair("crumb", &crumb);

                resp = self
                    .client
                    .send_with_retry(
                        http.get(url2.clone()).header("accept", "application/json"),
                        self.retry_override.as_ref(),
                    )
                    .await?;

                if !resp.status().is_success() {
                    let code = resp.status().as_u16();
                    let url_s = url2.to_string();
                    return Err(match code {
                        404 => crate::core::YfError::NotFound { url: url_s },
                        429 => crate::core::YfError::RateLimited { url: url_s },
                        500..=599 => crate::core::YfError::ServerError {
                            status: code,
                            url: url_s,
                        },
                        _ => crate::core::YfError::Status {
                            status: code,
                            url: url_s,
                        },
                    });
                }

                let body =
                    crate::core::net::get_text(resp, "search_v1", &self.query, "json").await?;
                if self.cache_mode != CacheMode::Bypass {
                    self.client.cache_put(&url2, &body, None).await;
                }
                return parse_screen_body(&body);
            }

            let url_s = url.to_string();
            return Err(match code {
                404 => crate::core::YfError::NotFound { url: url_s },
                429 => crate::core::YfError::RateLimited { url: url_s },
                500..=599 => crate::core::YfError::ServerError {
                    status: code,
                    url: url_s,
                },
                _ => crate::core::YfError::Status {
                    status: code,
                    url: url_s,
                },
            });
        }

        let body = crate::core::net::get_text(resp, "search_v1", &self.query, "json").await?;
        if self.cache_mode != CacheMode::Bypass {
            self.client.cache_put(&url, &body, None).await;
        }
        parse_screen_body(&body)
    }
    fn append_query_params(
        url: &mut Url,
        query: &str,
        quotes_count: Option<u32>,
        lang: Option<&str>,
        region: Option<&str>,
    ) {
        let mut qp = url.query_pairs_mut();
        qp.append_pair("scrIds", query);
        if let Some(n) = quotes_count {
            qp.append_pair("count", &n.to_string());
        }
        if let Some(l) = lang {
            qp.append_pair("lang", l);
        } else {
            qp.append_pair("lang", "en-US");
        }
        if let Some(r) = region {
            qp.append_pair("region", r);
        } else {
            qp.append_pair("region", "US");
        }
        qp.append_pair("corsDomain", "finance.yahoo.com");
        qp.append_pair("formatted", "false");
        qp.append_pair("sortField", "ticker");
        qp.append_pair("sortAsc", "false");
    }
}

/* ---------------- Types returned by this module ---------------- */

/// The response from a search query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScreenResponse {
    /// The total number of quote results found.
    pub count: Option<u32>,
    /// A list of quote results matching the query.
    pub quotes: Vec<SearchQuote>,
}

/// A quote result from a search query. PartialEq, Eq,
#[derive(Debug, Clone,  Serialize)]
pub struct SearchQuote {
    /// The ticker symbol.
    pub symbol: String,
    /// The short name of the company or asset.
    pub shortname: Option<String>,
    /// The long name of the company or asset.
    pub longname: Option<String>,
    /// The type of the quote (e.g., "EQUITY", "ETF").
    pub quote_type: Option<String>,
    /// The exchange the asset is traded on.
    pub exchange: Option<String>,
    /// The display name of the exchange.
    pub exch_disp: Option<String>,
    /// The display name of the asset type.
    pub type_disp: Option<String>,
    /// Price change in percent.
    pub change_percent: Option<f32>
}

impl PartialEq for SearchQuote {
    fn eq(&self, other: &Self) -> bool {
        self.symbol == other.symbol && self.longname == other.longname && self.exchange == other.exchange
    }
}

impl Eq for SearchQuote {}

/* ------------- Minimal serde mapping of /v1/finance/screen ------------- */
#[derive(Deserialize,Debug,Clone)]
struct V1ScreenEnvelope {
    #[allow(dead_code)]
    explains: Option<serde_json::Value>,
    count: Option<i64>,
    quotes: Option<Vec<V1SearchQuote>>,
    #[allow(dead_code)]
    news: Option<serde_json::Value>,
    #[allow(dead_code)]
    nav: Option<serde_json::Value>,
    #[allow(dead_code)]
    lists: Option<serde_json::Value>,
}

#[derive(Deserialize,Debug,Clone)]
struct V1SearchQuote {
    #[serde(default)]
    symbol: Option<String>,
    #[serde(rename = "shortName")]
    #[serde(default)]
    shortname: Option<String>,
    #[serde(rename = "longName")]
    #[serde(default)]
    longname: Option<String>,
    #[serde(rename = "quoteType")]
    #[serde(default)]
    quote_type: Option<String>,
    #[serde(default)]
    exchange: Option<String>,
    #[serde(rename = "exchDisp")]
    #[serde(default)]
    exch_disp: Option<String>,
    #[serde(rename = "typeDisp")]
    #[serde(default)]
    type_disp: Option<String>,
    #[serde(rename = "regularMarketChangePercent")]
    #[serde(default)]
    change_percent: Option<f32>,
}

const SCREENER_PREDEFINED_QUERIES: [&str; 16] = [
"aggressive_small_caps", "day_gainers", "day_losers", "intradayprice", "growth_technology_stocks", "most_actives",
"most_shorted_stocks", "small_cap_gainers", "undervalued_growth_stocks", "undervalued_large_caps", "conservative_foreign_funds",
"high_yield_bond", "portfolio_anchors", "solid_large_growth_funds", "solid_midcap_growth_funds", "top_mutual_funds"
];
