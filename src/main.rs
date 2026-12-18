use alpacars::data::enums::{DataFeed, TimeFrame, TimeFrameUnit};
use alpacars::data::historical::stock::{StockBarsRequest, StockHistoricalDataClient};
use jiff::Timestamp;
use serde::Deserialize;
use std::time::Duration;
use tokio::time::interval;

#[derive(Debug, Deserialize)]
struct Config {
    feed: DataFeed,
    timeframe: TimeframeCfg,
    poll_secs: u64,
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
    #[serde(default = "default_label")]
    label: String,
    #[serde(default = "default_true")]
    enabled: bool,
}
fn default_label() -> String {
    String::new()
}
fn default_true() -> bool {
    true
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

    let mut ticker = interval(Duration::from_secs(cfg.poll_secs));

    // Main entry point into Alpaca
    let data = StockHistoricalDataClient::new(Some(&key), Some(&secret), false)?;

    // set timeframe from config.toml
    let start: Timestamp = format!("{}T00:00:00Z", cfg.start_date).parse::<jiff::Timestamp>()?;
    let end: Timestamp = format!("{}T23:59:59Z", cfg.end_date).parse::<jiff::Timestamp>()?;
    let timeframe = TimeFrame::new(cfg.timeframe.amount, cfg.timeframe.unit);

    // Set the backtester running
    // Loop until ctrl + c is pressed
    println!("running (better go catch it)...");
    loop {
        tokio::select! {
        _ = ticker.tick() => {
            println!("\n--- PULL ---");

            let symbols: Vec<String> = cfg.stocks.iter().filter(|s| s.enabled).map(|s| s.ticker.clone()).collect();

            // setup request to API
            let req = StockBarsRequest {
                symbols: symbols.clone(),
                timeframe: Some(timeframe.clone()),
                start: Some(start),
                end: Some(end),
                feed: Some(cfg.feed.clone()),
                ..Default::default()
            };

            // data pulled for each stock stored in bars then print each entry
            let bars = data.get_stock_bars(&req).await?;
            for (symbol, symbol_bars) in &bars {
                let label = cfg.stocks.iter().find(|s| s.ticker == *symbol).map(|s| s.label.as_str()).unwrap_or(symbol);
                println!("{label} ({symbol}): {} bars", symbol_bars.len());
            }

        }
        _ = tokio::signal::ctrl_c() => break,
        }
    }

    println!("Cleaned up and closing.");
    Ok(())
}
