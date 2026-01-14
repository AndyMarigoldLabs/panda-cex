# CORE-053 to CORE-056 Market Data Engine - Historical Data

Status: Draft

## Purpose
Define storage and query for historical market data.

## Storage Model
- Trade store: append-only from WAL trade events, partitioned by pair and time.
- Candles store: aggregated intervals with rollups.
- Book snapshots store: periodic full depth snapshots with metadata.
- Aggregated stats store: 24h rolling and daily aggregates.

## Candlestick Generation (CORE-053)
- Build candles from trade stream with interval alignment.
- Handle empty intervals by carrying forward last close.

## Historical Trades (CORE-054)
- Query by pair, time range, and trade_id.
- Support pagination with consistent ordering.

## Order Book Snapshots (CORE-055)
- Snapshot at fixed intervals and on-demand.
- Store checksum and last_event_seq (WAL order) for validation.

## Aggregated Rollups (CORE-056)
- Precompute volume, notional, VWAP, high or low for common ranges.
- Background jobs update rollups incrementally.

## Failure Modes
- Backfill gaps: rebuild from WAL trade stream.
- Snapshot corruption: fallback to previous snapshot and rebuild from WAL.

## Test Plan
- Backfill validation against reference datasets.
- Query correctness with pagination and ordering.
- Snapshot restore integrity tests.
