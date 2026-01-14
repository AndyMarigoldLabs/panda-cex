# CORE-003 to CORE-008 Matching Engine Reliability Design

Status: Draft

## Purpose
Define deterministic event ordering, audit log design, backpressure, per-pair scaling, crash recovery, and hot restart validation for the matching engine.

## Goals
- Deterministic ordering and replay.
- Zero message loss with durable WAL and ack/retry.
- Bounded in-memory routing with backpressure.
- Independent per-pair lifecycle and scaling.
- Crash recovery via snapshot + replay.
- Hot restart validation of book and positions.

## Non-Goals
- Full log tech selection.
- Cross-pair atomicity beyond OCO or bracket inside a pair.
- Full monitoring or alerting design.

## Deterministic Ordering and Audit Log (CORE-003)
- Single-writer engine per trading pair.
- Commands processed strictly in command_seq order from the sequencer/SPSC ring.
- Matching uses stable price-time priority; tie-breaker is arrival order from command_seq.
- Each command produces a deterministic list of events with event_index.
- WAL is append-only; event_seq increments monotonically.

### Audit Log Streams
- WAL: command + event records, ordered by command_seq and event_seq.
- Output ring buffers: low-latency fan-out for publishers.
- Snapshot metadata: snapshot_id, last_command_seq, book_checksum.
- Snapshot metadata records are appended to the WAL for replay validation.

## Zero Message Loss (CORE-004)
- At-least-once delivery from gateway to sequencer; idempotent command_id.
- Sequencer assigns command_seq and writes into the SPSC ring.
- Engine appends to WAL; ack only after WAL append succeeds.
- If WAL append fails, engine stops consuming and emits EngineStatus(degraded).
- Retry semantics: gateway retries only on no-ack; dedupe by command_id.

## In-Memory Routing and Backpressure (CORE-005)
- SPSC ring per pair with bounded size.
- Sequencer refuses new commands when ring exceeds high watermark.
- Backpressure signal propagates to gateway handlers for throttling or reject.
- Optional drop policy for low-priority system commands (not order flow).

## Per-Pair Instances (CORE-006)
- One engine instance per pair, single-threaded loop for determinism.
- Control plane assigns pairs to nodes, supports rebalance and drain.
- Lifecycle states: starting, active, draining, halted.

## Crash Recovery (CORE-007)
- Periodic snapshots: full book + last_command_seq + checksums.
- Memory-mapped snapshot file with atomic swap on completion.
- On restart: load latest snapshot, replay WAL from last_command_seq + 1.
- WAL event stream is authoritative for post-trade state; reconcile if mismatch.
- WAL fanout can replicate append operations to multiple sinks for HA.

## Hot Restart Validation (CORE-008)
- Recompute book checksum after replay.
- Validate positions by replaying WAL events to last_event_seq.
- If checksum mismatch: halt and alert, require operator intervention.
- Validation passes before accepting new commands.

## Failure Modes
- WAL unavailable: engine halts and emits EngineStatus(halted).
- WAL append failure: engine stops processing and alerts.
- Snapshot corruption: fallback to previous snapshot, replay full WAL.
- Backpressure saturation: sequencer rejects new commands.

## Test Plan
- Deterministic replay across repeated runs.
- Crash during command processing; verify no lost or duplicated events.
- Backpressure behavior under sustained overload.
- Snapshot integrity with checksum verification.
- Hot restart validation with intentional mismatch cases.

## Open Questions
- Snapshot cadence vs log replay time.
- WAL implementation choice and replication strategy.
- Backpressure policy for system commands vs order flow.
