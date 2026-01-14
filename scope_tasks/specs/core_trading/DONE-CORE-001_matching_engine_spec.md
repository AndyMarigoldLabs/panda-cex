# CORE-001 Matching Engine Service Boundaries and Event Sequencing

Status: Draft

## Purpose
Define the matching engine service boundaries, inputs/outputs, and deterministic event sequencing rules required to meet performance and auditability targets.

## Goals
- Deterministic, replayable matching for every trading pair.
- Clear service boundaries for pre-trade validation, matching, and post-trade processing.
- Explicit input/output contracts and ordering rules.
- SLOs aligned with throughput and latency targets.

## Non-Goals
- UI/UX design or client APIs.
- Custody, wallet accounting, or ledger implementation.
- Risk models beyond pre-trade validation gates.

## Service Boundaries
1. Gateway Handlers (ingress, multi-threaded)
   - Accept client orders over REST/WebSocket/FIX.
   - Normalize requests, assign `command_id`, perform auth and rate limiting.
   - Execute pre-trade risk/validation before sequencing.
2. Sequencer (single-threaded, per trading pair)
   - Assigns `command_seq` in strict arrival order for the pair.
   - Writes validated commands into an SPSC ring buffer.
   - Applies backpressure or rejects when the ring is full.
3. Matching Engine (this service, single-threaded, pinned to core)
   - Owns order books per trading pair.
   - Consumes the SPSC ring and performs deterministic matching.
   - Does not mutate balances or positions directly.
4. WAL (memory-mapped, append-only)
   - Engine appends command + event records as the audit source of truth.
   - Provides replay and recovery for crash restart.
5. Output Ring Buffers
   - Fan-out of engine events to publisher threads.
   - Used for low-latency delivery without blocking the engine loop.
6. Publisher Layer (multi-threaded)
   - Market data feed, user acks, and drop copy consume output rings.
   - Can resync from WAL on gap detection.
7. Post-Trade Services
   - Positions, fees, PnL, wallet ledger, and notifications consume events.

## Architecture Overview (per trading pair)
```
+---------------------------------------------------------------------------+
|                               GATEWAY LAYER                               |
|  +---------+ +---------+ +---------+ +---------+                          |
|  | TCP/WS  | | TCP/WS  | | TCP/WS  | | TCP/WS  |  (multi-threaded)         |
|  | Handler | | Handler | | Handler | | Handler |                          |
|  +----+----+ +----+----+ +----+----+ +----+----+                          |
|       |           |           |           |                               |
|       +-----------+-----+-----+-----------+                               |
|                       v                                                  |
|               +------------------+                                       |
|               | Pre-Trade        |  (risk/limits/auth)                    |
|               | Validation       |                                       |
|               +--------+---------+                                       |
|                       v                                                  |
|                  +-----------+                                           |
|                  | Sequencer |  (single-threaded: assigns seq #)         |
|                  +-----+-----+                                           |
+------------------------|--------------------------------------------------+
                         v
                  +--------------+
                  | SPSC Ring    |  (lock-free, pre-allocated)
                  | Buffer       |
                  +------+-------+
                         v
+----------------------------------------------------------------------------+
|          MATCHING ENGINE (single-threaded, pinned to core)                |
|                                                                            |
|  +--------------------------------------------------------------------+    |
|  | OrderBook                                                          |    |
|  |  +------------+  +-----------+  +-------------------------------+  |    |
|  |  | OrderArena |  | Order Map |  | BookSides                     |  |    |
|  |  | (slab)     |  | (NoHash)  |  |  +-------+ +-------+           |  |    |
|  |  | [O][O][O]  |  | ID->Handle|  |  | Bids  | | Asks  |           |  |    |
|  |  | [_][O][_]  |  |           |  |  |Bitmap | |Bitmap |           |  |    |
|  |  | [O][_][O]  |  |           |  |  |Chunks | |Chunks |           |  |    |
|  |  +------------+  +-----------+  |  |Levels | |Levels |           |  |    |
|  |                                  +-------------------------------+  |    |
|  +--------------------------------------------------------------------+    |
|                          |                                                 |
|                          v                                                 |
|                  +---------------+                                         |
|                  | WAL           |  (memory-mapped, append-only)           |
|                  +-------+-------+                                         |
|                          |                                                 |
+--------------------------|-------------------------------------------------+
                           v
                  +----------------+
                  | Output Ring    |
                  | Buffers        |
                  +-------+--------+
                          v
+----------------------------------------------------------------------------+
|                           PUBLISHER LAYER                                  |
|  +--------------+ +---------------+ +---------------+                     |
|  | Market Data  | | User Acks     | | Drop Copy     |  (multi-threaded)    |
|  | Feed         | | Publisher     | | Feed          |                     |
|  +--------------+ +---------------+ +---------------+                     |
+----------------------------------------------------------------------------+
```

## Inputs to Matching Engine
Validated commands are sequenced by the gateway sequencer and delivered via the
SPSC ring buffer to the engine instance.

### Command Types
- NewOrder
- CancelOrder
- AmendOrder
- MassCancel
- SystemControl (halt, resume, snapshot, config version change)

### Required Command Fields (logical)
- command_id (globally unique)
- account_id
- trading_pair
- order_id (assigned by gateway or engine)
- client_order_id (optional, client-provided)
- order_type, side, quantity, price, time_in_force
- timestamp (ingress time, not for ordering)
- risk_version (validated rule set version)
- config_version (engine config compatibility)

## Outputs from Matching Engine
Engine outputs are appended to the WAL and written to output ring buffers for
downstream publishers.

### Event Types
- OrderAccepted / OrderRejected
- OrderResting / OrderFilled / OrderPartiallyFilled
- TradeExecuted (with match_id, price, quantity, maker/taker)
- OrderCancelled / CancelRejected
- OrderAmended / AmendRejected
- OrderExpired (GTD)
- BookSnapshot (periodic or on demand)
- EngineStatus (halted, resumed, degraded)

### Required Event Fields (logical)
- event_id (unique)
- command_id
- command_seq (see sequencing)
- event_seq (monotonic per engine instance)
- event_index (ordinal within a command)
- trading_pair
- timestamp (engine time, not for ordering)

## Event Sequencing Rules
- Single-writer per trading pair: each pair is owned by exactly one engine instance at a time.
- Commands are ordered by `command_seq` assigned by the per-pair sequencer.
- Engine processes commands strictly in `command_seq` order as delivered by the SPSC ring.
- For each command, events are emitted in a deterministic order using `event_index`.
- `event_seq` is monotonic per engine instance and matches WAL order.
- Ordering is guaranteed within a trading pair; no global ordering across pairs is required.

### Deterministic Event Order per Command
1. NewOrder
   - OrderAccepted
   - Zero or more TradeExecuted (price-time priority)
   - OrderFilled or OrderResting (if remaining quantity > 0)
2. CancelOrder
   - CancelAccepted
   - OrderCancelled
3. AmendOrder
   - AmendAccepted
   - Optional TradeExecuted
   - OrderFilled or OrderResting
4. Rejections
   - Single rejection event only (no side effects)

### Idempotency and Duplicate Delivery
- Matching engine must be idempotent on `command_id`.
- Duplicate commands return the same outcome as the original command.
- A command with a conflicting payload to an existing `command_id` is rejected.

## SLOs
- Matching engine processing latency (per command): p99 <= 100us.
- End-to-end order acknowledge (gateway to first engine event): p99 <= 1ms.
- Throughput: 5M+ ops/sec aggregate with horizontal scaling.
- Availability: 99.99% for matching and WAL within primary region.
- Zero message loss: no accepted command may be dropped without an audit trail.

## Failure Modes and Expected Behavior
- Sequencer unavailable: gateway rejects or buffers until sequencer recovers.
- SPSC ring full: gateway applies backpressure or rejects new commands.
- WAL append failure: engine stops accepting new commands and emits EngineStatus(degraded).
- Engine crash: recover from latest snapshot + replay WAL to last acked offset.
- Duplicate delivery: idempotent handling as defined above.
- Disk full or corruption: halt engine, alert, require operator intervention.
- Backpressure (downstream lag): engine continues to append to WAL, publisher can lag; alerts fire.
- Config version mismatch: reject command with explicit error.

## Test Plan
1. Deterministic replay
   - Same input log yields identical event stream and checksums.
2. Fault injection
   - Crash mid-command; restart and verify no duplicate or missing events.
3. Ordering invariants
   - Concurrency tests enforce price-time priority and strict sequence order.
4. Idempotency tests
   - Duplicate command delivery produces identical outputs.
5. Performance tests
   - Benchmark p99 processing latency and throughput targets.
6. Recovery tests
   - Snapshot restore + log replay to latest offset.

## Open Questions
- WAL record format and replication strategy.
- Snapshot cadence and consistency model with publishers.
- Cross-pair atomicity requirements (if any) for advanced order types.
