# CORE-048 to CORE-052 Market Data Engine - Real-Time Feeds

Status: Draft

## Purpose
Define real-time market data feeds derived from engine events.

## Inputs
- Output ring buffers per trading pair (engine events).
- WAL event stream for replay and recovery.
- Order book snapshots for initial sync.

## Feeds
### L1 Best Bid/Ask and Last Trade (CORE-048)
- Publish best bid, best ask, last trade price, and size.
- Include sequence number and event timestamp.

### L2 Aggregated Order Book (CORE-049)
- Publish depth updates with price level aggregates.
- Provide periodic snapshots for resync.

### L3 Order Updates (CORE-050)
- Publish per-order add, update, and remove events.
- Access controlled; only authorized subscribers.

### Trade Stream (CORE-051)
- Publish trades in execution order with trade_id and maker or taker.

### Ticker (CORE-052)
- Rolling 24h stats: last price, price change, high or low, volume, quote volume.

## Sequencing and Recovery
- All feeds include sequence numbers from event_seq (WAL order).
- Publishers consume output rings and fall back to WAL on gaps.
- Subscribers can request snapshot + delta replay.
- Gap detection triggers resync from WAL.

## Failure Modes
- Publisher lag: emit health metrics and throttle output.
- Output ring overflow: drop to WAL replay path and alert.
- Sequence gaps: request replay from WAL.

## Test Plan
- Feed output matches book state for simulated trades.
- Gap recovery with missed packets.
- Latency checks for p99 publish time.
