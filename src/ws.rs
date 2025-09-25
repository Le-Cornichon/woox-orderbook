use tokio_tungstenite::{connect_async, tungstenite::Message};
use futures_util::{StreamExt, SinkExt};
use reqwest::Client;
use serde_json::json;
use tokio::sync::mpsc;
use crate::orderbook::OrderBook;
use crate::types::{Snapshot, WsUpdate, WsDataUpdate};
use std::error::Error;

const CHANNEL_CAP: usize = 10_000;
const SYMBOL: &str = "PERP_ETH_USDT";
const DEPTH: u64 = 50;

/// Subscribes to the websocket, fetches the initial snapshot, and maintains the `OrderBook`. This is the only public function exported from the `ws` module.
pub async fn run() -> Result<(), Box<dyn Error>> {
    let (tx, mut rx) = mpsc::channel::<WsDataUpdate>(CHANNEL_CAP);
    let url = "wss://wss.woox.io/v3/public";
    let (ws_stream, _) = connect_async(url).await?;
    let (mut write, mut read) = ws_stream.split();
    let tx_reader = tx.clone();
    // spawn the reader task: subscribe and forward updates into the channel
    tokio::spawn(async move {
        let sub_msg = serde_json::to_string(&json!({
            "cmd": "SUBSCRIBE",
            "params": [ format!("orderbookupdate@{}@{}", SYMBOL, DEPTH) ]
        })).unwrap();
        let _ = write.send(Message::Text(sub_msg)).await;
        while let Some(msg) = read.next().await {
            if let Ok(Message::Text(text)) = msg {
                match serde_json::from_str::<WsUpdate>(&text) {
                    Ok(update) => {
                        if update.topic.contains("orderbookupdate") {
                            if let Err(e) = tx_reader.send(update.data).await {
                                eprintln!("Processor dropped: {}", e);
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to parse WS update: {}\nraw: {}", e, text);
                    }
                }
            }
        }
    });
    let client = Client::new();
    let mut ob = OrderBook::new();
    let snap = fetch_snapshot(&client).await?;
    ob.load_snapshot(snap)?;
    ob.print_columnar();
    while let Some(u) = rx.recv().await {
        if u.prevTs == ob.last_ts() {
            ob.apply_update(&u);
            ob.set_ts(u.ts);
            ob.print_columnar();
        } else if u.prevTs > ob.last_ts() {
            eprintln!("Gap detected: prevTs {} > last {}, resetting order book", u.prevTs, ob.last_ts());
            ob = OrderBook::new();
            let snap = fetch_snapshot(&client).await?;
            ob.load_snapshot(snap)?;
            ob.print_columnar();
        } else {
            eprintln!("Ignoring stale update: prevTs {} < last {}", u.prevTs, ob.last_ts());
        }
    }

    Err("WebSocket stream closed".into())
}

/// fetch snapshot via REST.
async fn fetch_snapshot(client: &Client) -> Result<Snapshot, Box<dyn Error>> {
    let url = format!(
        "https://api.woox.io/v3/public/orderbook?maxLevel={}&symbol={}",
        DEPTH, SYMBOL
    );
    let resp: Snapshot = client.get(&url).send().await?.json().await?;
    if !resp.success {
        return Err("Snapshot GET unsuccess".into());
    }
    Ok(resp)
}
