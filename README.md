## WOO X Exchange Information

### Physical location
- Unknown.  
- `nslookup` for `api.woox.io` resolves to **34.8.79.197**.

### Order book websocket publish frequency
- Depth 50 updates every **50ms**  
- Depth 200 updates every **100ms**  
- Depth 500 updates every **200ms**

### Order entry via websocket
- **Not supported**.  
- Orders must be submitted via REST API.

### Other market data available via websocket
- Orderbook update  
- Orderbook update (RPI)  
- BBO  
- BBO (RPI)  
- Trade  
- Ticker  
- Kline  
- Index price  
- Mark price  
- Estimated funding rate  
- Open interest  

### Order entry rate limits
- REST order placement is 5 requests per 1 symbol per 1 second.

### Maker and taker fees

#### Spot trading fees
- Maker: **0.08%**  
- Taker: **0.10%**

#### Futures trading fees
- Maker: **0.02%**  
- Taker: **0.05%**

#### Tiered fee schedule
| Tiers | 30 Day Volume (USDC) | WOO staking level             | Maker   | Taker   |
|-------|-----------------------|-------------------------------|---------|---------|
| 1     | 0-500k                | -                             | 0.03%   | 0.06%   |
| 2     | 500k-2.5M             | Level 1-3 (1.8k-35.9k WOO)    | 0.02%   | 0.05%   |
| 3     | 2.5M-10M              | Level 4-5 (35.9k-189.6k WOO)  | 0.015%  | 0.045%  |
| 4     | 10M-50M               | Level 6 (189.6k-430.7k WOO)   | 0.01%   | 0.04%   |
| 5     | 50M-125M              | Level 7 (430.7k-976k WOO)     | 0.005%  | 0.035%  |
| 6     | Above 125M            | Level 8-10 (Above 976k WOO)   | 0%      | 0.03%   |