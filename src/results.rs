use jiff::Timestamp;

// One completed round trip.
#[derive(Debug, Clone)]
pub struct Trade {
    pub symbol: String,
    pub entry_time: Timestamp,
    pub entry_price: f64,
    pub exit_time: Timestamp,
    pub exit_price: f64,
    pub qty: f64,
    pub bars_held: usize,
}

impl Trade {
    pub fn pnl(&self) -> f64 {
        (self.exit_price - self.entry_price) * self.qty
    }
    pub fn pnl_pct(&self) -> f64 {
        (self.exit_price / self.entry_price - 1.0) * 100.0
    }
}

#[derive(Debug)]
pub struct SymbolResult {
    pub symbol: String,
    pub label: String,
    pub trades: Vec<Trade>,
}

#[derive(Debug, Default)]
pub struct Summary {
    pub total_pnl: f64,
    pub avg_pct: f64,
    pub best: Option<Trade>,
    pub worst: Option<Trade>,
    pub trade_count: usize,
}

impl Summary {
    pub fn from(results: &[SymbolResult]) -> Self {
        let mut s = Summary::default();
        for r in results {
            for t in &r.trades {
                s.total_pnl += t.pnl();
                s.avg_pct += t.pnl_pct();
                s.trade_count += 1;

                let pct = t.pnl_pct();

                let best_pct = s.best.as_ref().map_or(f64::MIN, |b| b.pnl_pct());
                if pct > best_pct {
                    s.best = Some(t.clone());
                }

                let worst_pct = s.worst.as_ref().map_or(f64::MAX, |w| w.pnl_pct());
                if pct < worst_pct {
                    s.worst = Some(t.clone());
                }
            }
        }
        if s.trade_count > 0 {
            s.avg_pct /= s.trade_count as f64;
        }
        s
    }
}

pub fn print_results(results: &[SymbolResult]) {
    println!("\n{}", "=".repeat(102)); // divider
    println!(
        "{:<18} {:<22} {:<22} {:>9} {:>9} {:>9} {:>7}",
        "SYMBOL", "ENTRY", "EXIT", "ENTRY $", "EXIT $", "P&L %", "BARS"
    ); // formatted header
    println!("{}", "-".repeat(102)); // divider

    // formatted results
    for r in results {
        for t in &r.trades {
            println!(
                "{:<18} {:<22} {:<22} {:>9.2} {:>9.2} {:>8.2}% {:>7}",
                format!("{} ({})", r.label, r.symbol),
                t.entry_time.to_string(),
                t.exit_time.to_string(),
                t.entry_price,
                t.exit_price,
                t.pnl_pct(),
                t.bars_held
            );
        }
    }

    let s = Summary::from(results);
    println!("{}", "=".repeat(102)); // divider
    println!(
        "trades: {}   total P&L: ${:.2}   avg: {:.2}%",
        s.trade_count, s.total_pnl, s.avg_pct
    ); // formatted results

    println!("{}", "=".repeat(102)); // divider
}
