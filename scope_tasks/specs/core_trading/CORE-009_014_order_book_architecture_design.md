# CORE-009 to CORE-014 Order Book Architecture Design

Status: Draft

## Purpose
Define data structures, matching logic, concurrency model, sharding, persistence, and snapshot mechanisms for the order book.

## Goals
- Price-time priority matching with deterministic behavior.
- Configurable depth and efficient best-price access.
- Single-writer updates with low contention.
- Snapshot and checksum support for recovery.

## Non-Goals
- UI-level book rendering.
- Cross-venue aggregation.

## Data Model
- Order: order_id, side, price, quantity, remaining_qty, timestamp, flags.
- OrderArena: slab storing orders densely; returns stable handles.
- OrderMap: NoHash map from order_id -> order handle.
- PriceLevel: price, FIFO queue of handles, aggregate_qty.
- BookSides: bitmap + chunked level arrays for best-price scan.

## Price Representation
- Prices and quantities are fixed-point `u64` with 8 decimals.
- `PRICE_SCALE = 100_000_000`, `QTY_SCALE = 100_000_000`.
- Conversion helpers `parse_price`, `format_price`, `parse_quantity`, `format_quantity` run off the hot path.

## Matching Logic (CORE-009)
- Orders match against opposing side using best price, FIFO at each price level.
- Visible orders have priority over hidden orders at the same price.
- Partial fills update remaining_qty and level aggregates.

## Multi-Level Book (CORE-010)
- Price levels stored in chunked arrays per side with an occupancy bitmap.
- Depth configurable by pair; full depth retained in engine, L2 depth by publisher.
- Bitmap scan yields O(1) best-price discovery; level updates are O(1).

## Concurrency Model (CORE-011)
- Single-threaded engine per pair for deterministic matching.
- Lock-free SPSC ring from sequencer into the engine.
- Read-only snapshots for external consumers to avoid locking.

## Sharding and Routing (CORE-012)
- Pair key routes to owning engine instance.
- Control plane updates routing tables with epoch versioning.
- Draining state handles handoff without losing events.

## Persistence (CORE-013)
- Snapshot-based persistence; WAL event stream is authoritative.
- Snapshot contains full book state, aggregate totals, and checksums.

## Snapshot and Checksum (CORE-014)
- Snapshot captures order arena, order map, bid/ask levels, and metadata.
- Deterministic serialization for checksum stability.
- Checksum stored in WAL for validation on replay.
- Snapshot checksum is computed over the serialized `OrderBookSnapshot` bytes (xxh3_64).
- Snapshot files are written atomically via temp file + rename.

## Failure Modes
- Queue overflow: backpressure triggers upstream throttling.
- Snapshot failure: retry with exponential backoff; alert on repeat failure.
- Checksum mismatch: halt engine and require manual reconciliation.

## Test Plan
- Concurrency tests for FIFO and price ordering.
- Snapshot/restore equivalence tests with checksum validation.
- Fuzz tests for insert/cancel/amend ordering.
