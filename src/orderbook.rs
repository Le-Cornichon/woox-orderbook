use std::collections::BTreeMap;
use crate::types::Snapshot;

const PRICE_SCALE: u128 = 100;

pub struct OrderBook {
    bids: BTreeMap<u64, f64>,
    asks: BTreeMap<u64, f64>,
    ts: u64,
}

impl OrderBook {
    /// Create an empty order book.
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            ts: 0,
        }
    }
    /// Print a top-5 view to stdout.
    pub fn print_columnar(&self) {
        println!("\n=== Order Book (Top 5) ts: {}", self.ts);
        println!("{:<15} {:<15} | {:<15} {:<15}", "Bid Price", "Bid Qty", "Ask Price", "Ask Qty");
        println!("{:-<15} {:-<15} | {:-<15} {:-<15}", "---------------", "---------------", "---------------", "---------------");
        let mut bid_iter = self.bids.iter().rev();
        let mut ask_iter = self.asks.iter();
        for _ in 0..5 {
            let bid_line = if let Some((p, q)) = bid_iter.next() {
                let price = *p as f64 / PRICE_SCALE as f64;
                format!("{:<15} {:<15}", price, q)
            } else {
                "N/A     N/A    ".to_string()
            };
            let ask_line = if let Some((p, q)) = ask_iter.next() {
                let price = *p as f64 / PRICE_SCALE as f64;
                format!("{:<15} {:<15}", price, q)
            } else {
                "N/A     N/A    ".to_string()
            };
            println!("{:<15} | {:<15}", bid_line, ask_line);
        }
        println!();
    }
    /// Load a snapshot
    pub fn load_snapshot(&mut self, resp: Snapshot) -> Result<(), Box<dyn std::error::Error>> {
        self.bids.clear();
        self.asks.clear();
        for ab in &resp.data.bids {
            let price_int = Self::parse_price_to_int(ab.price())?;
            let qty: f64 = ab.quantity().parse()?;
            if qty > 0.0 {
                self.bids.insert(price_int, qty);
            }
        }
        for ab in &resp.data.asks {
            let price_int = Self::parse_price_to_int(ab.price())?;
            let qty: f64 = ab.quantity().parse()?;
            if qty > 0.0 {
                self.asks.insert(price_int, qty);
            }
        }
        self.ts = resp.timestamp;
        Ok(())
    }
    // Parse price from string to int
    fn parse_price_to_int(price_str: &str) -> Result<u64, Box<dyn std::error::Error>> {
        let parts: Vec<&str> = price_str.split('.').collect();
        if parts.len() > 2 {
            return Err("Invalid price format".into());
        }
        let mut int_str = parts[0].to_string();
        if parts.len() == 2 {
            let decimals = parts[1];
            if decimals.len() > 2 {
                return Err("Price exceeds 2 decimals".into());
            }
            int_str.push_str(&format!("{:0<2}", decimals));
        } else {
            int_str.push_str("00");
        }
        Ok(int_str.parse()?)
    }
    /// Apply update
    pub fn apply_update(&mut self, update: &crate::types::WsDataUpdate) {
        for ab in &update.bids {
            if let Ok(price_int) = Self::parse_price_to_int(ab.price()) {
                if let Ok(qty) = ab.quantity().parse::<f64>() {
                    if qty > 0.0 {
                        self.bids.insert(price_int, qty);
                    } else {
                        self.bids.remove(&price_int);
                    }
                }
            }
        }
        for ab in &update.asks {
            if let Ok(price_int) = Self::parse_price_to_int(ab.price()) {
                if let Ok(qty) = ab.quantity().parse::<f64>() {
                    if qty > 0.0 {
                        self.asks.insert(price_int, qty);
                    } else {
                        self.asks.remove(&price_int);
                    }
                }
            }
        }
    }
    pub fn set_ts(&mut self, ts: u64) {
        self.ts = ts;
    }
    pub fn last_ts(&self) -> u64 {
        self.ts
    }
}
