use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Snapshot {
    pub success: bool,
    pub timestamp: u64,
    pub data: WsDataSnapshot,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum AskBid {
    Obj { price: String, quantity: String },
    Arr(String, String),
}

impl AskBid {
    pub fn price(&self) -> &str {
        match self {
            AskBid::Obj { price, .. } => price,
            AskBid::Arr(p, _) => p,
        }
    }
    pub fn quantity(&self) -> &str {
        match self {
            AskBid::Obj { quantity, .. } => quantity,
            AskBid::Arr(_, q) => q,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct WsDataSnapshot {
    pub asks: Vec<AskBid>,
    pub bids: Vec<AskBid>,
}

#[derive(Debug, Deserialize)]
pub struct WsDataUpdate {
    pub asks: Vec<AskBid>,
    pub bids: Vec<AskBid>,
    pub s: String,
    pub prevTs: u64,
    pub ts: u64,
}

#[derive(Debug, Deserialize)]
pub struct WsUpdate {
    pub topic: String,
    pub data: WsDataUpdate,
    pub ts: u64,
}
