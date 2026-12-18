use alpacars::data::historical::stock::{StockBarsRequest, StockHistoricalDataClient};
use serde::Deserialize;
use std::time::Duration;
use tokio::signal;
use tokio::time::interval;

#[derive(Debug, Deserialize)]
struct Config {
    feed: String,
    timeframe: Timeframe,
    poll_secs: u64,
    stocks: Vec<SymbolEntry>,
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

#[derive(Debug, Deserialize)]
enum Timeframe {
    #[serde(rename = "1Min")]
    OneMinute,
    #[serde(rename = "5Min")]
    FiveMinute,
    #[serde(rename = "1Hour")]
    OneHour,
    #[serde(rename = "1Day")]
    OneDay,
} // rename because you cannot have number infront

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Init the backtester environment
    println!("The Workbench");

    // Get .env variables
    dotenvy::dotenv().ok();
    let key = std::env::var("APCA_KEY").expect("missing key");
    let secret = std::env::var("APCA_SECRET").expect("missing secret");

    // Load config.toml
    let cfg = load_config("config.toml")?;

    let mut ticker = interval(Duration::from_secs(cfg.poll_secs));

    // Main entry point into Alpaca
    let data = StockHistoricalDataClient::new(Some(&key), Some(&secret), false)?;

    // Set the backtester running
    // Loop until ctrl + c is pressed
    println!("running (better go catch it)...");
    loop {
        tokio::select! {
        _ = ticker.tick() => {
            println!("\n--- PULL ---");

            let symbols: Vec<String> = cfg.stocks.iter().filter(|s| s.enabled).map(|s| s.ticker.clone()).collect();

            // pull 3 bars of data every poll_secs
            let bars = data.get_stock_bars(&StockBarsRequest {
                symbols,
                limit: Some(3),
                ..Default::default()
            }).await?;

            for (symbol, symbol_bars) in &bars {
                let label = cfg.stocks.iter().find(|s| s.ticker == *symbol).map(|s| s.label.as_str()).unwrap_or(symbol);
                println!("{label} ({symbol}): {} bars", symbol_bars.len());
            }

        }
        _ = signal::ctrl_c() => {
            // Break out when ctrl + c is pressed
            println!("\nCleaning up\n");
            break;
        }
        }
    }

    println!("Finished Closing");
    Ok(())
}

fn load_config(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let cfg: Config = toml::from_str(&text)?;
    Ok(cfg)
}
