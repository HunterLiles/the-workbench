use alpacars::data::enums::{DataFeed, TimeFrame, TimeFrameUnit};
use alpacars::data::historical::stock::{StockBarsRequest, StockHistoricalDataClient};
use alpacars::data::models::Bar;
use jiff::Timestamp;
use serde::Deserialize;

mod results;
use results::{SymbolResult, Trade, print_results};

#[derive(Debug, Deserialize)]
struct Config {
    feed: DataFeed,
    timeframe: TimeframeCfg,
    stocks: Vec<SymbolEntry>,
    start_date: String,
    end_date: String,
}

#[derive(Debug, Deserialize)]
struct TimeframeCfg {
    amount: u32,
    unit: TimeFrameUnit,
}

#[derive(Debug, Deserialize, Clone)]
struct SymbolEntry {
    ticker: String,
    label: String,
    enabled: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Init the backtester environment
    println!("The Workbench");

    // Get .env variables
    dotenvy::dotenv().ok();
    let key = std::env::var("APCA_KEY").expect("missing key");
    let secret = std::env::var("APCA_SECRET").expect("missing secret");

    // Load config.toml
    let text = std::fs::read_to_string("config.toml")?;
    let cfg: Config = toml::from_str(&text)?;

    // Main entry point into Alpaca
    let data = StockHistoricalDataClient::new(Some(&key), Some(&secret), false)?;

    // set timeframe from config.toml
    let start: Timestamp = format!("{}T00:00:00Z", cfg.start_date).parse::<jiff::Timestamp>()?;
    let end: Timestamp = format!("{}T23:59:59Z", cfg.end_date).parse::<jiff::Timestamp>()?;
    let timeframe = TimeFrame::new(cfg.timeframe.amount, cfg.timeframe.unit);

    // setup request to API
    let symbols: Vec<String> = cfg
        .stocks
        .iter()
        .filter(|s| s.enabled)
        .map(|s| s.ticker.clone())
        .collect();
    let req = StockBarsRequest {
        symbols: symbols.clone(),
        timeframe: Some(timeframe.clone()),
        start: Some(start),
        end: Some(end),
        feed: Some(cfg.feed.clone()),
        ..Default::default()
    };
    let labels: std::collections::HashMap<&str, &str> = cfg
        .stocks
        .iter()
        .map(|s| (s.ticker.as_str(), s.label.as_str()))
        .collect();

    // Fetch stock information
    println!("fetching ...");
    let bars = data.get_stock_bars(&req).await?;

    // Loop over each symbol for testing
    let mut results = Vec::new();
    for (symbol, symbol_bars) in &bars {
        let label = labels.get(symbol.as_str()).copied().unwrap_or(symbol);
        results.push(buy_and_hold(symbol, label, symbol_bars));
    }

    print_results(&results);
    Ok(())
}

// NOTE : Use this for testing against
fn buy_and_hold(symbol: &str, label: &str, bars: &[Bar]) -> SymbolResult {
    let mut trades = Vec::new();

    if bars.len() >= 2 {
        let entry = &bars[0]; // buy at the start
        let exit = &bars[bars.len() - 1]; // sell at the end
        trades.push(Trade {
            symbol: symbol.to_string(),
            entry_time: entry.timestamp,
            entry_price: entry.close,
            exit_time: exit.timestamp,
            exit_price: exit.close,
            qty: 1.0, // just one share
            bars_held: bars.len() - 1,
        }); // put all the information into trades
    }

    SymbolResult {
        symbol: symbol.to_string(),
        label: label.to_string(),
        trades,
    }
}
