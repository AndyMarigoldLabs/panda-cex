# Core Trading Infrastructure

## Matching Engine (Rust)
- [x] CORE-001 Define matching engine service boundaries, inputs/outputs, and event sequencing rules.
  - AC: Spec approved with SLOs, failure modes, and test plan.
  - Spec draft: scope_tasks/specs/core_trading/DONE-CORE-001_matching_engine_spec.md
- [x] CORE-002 Define latency budget and benchmarking harness for 5M+ ops/sec and sub-100us p99 matching.
  - AC: Spec approved with SLOs, failure modes, and test plan.
  - Spec draft: scope_tasks/specs/core_trading/CORE-002_latency_benchmarking_spec.md
- [x] CORE-003 Implement deterministic event ordering and replayable WAL event stream for all order events.
  - AC: Deterministic replay and fault-injection tests pass; p99 latency meets target.
  - Design draft (CORE-003..CORE-008): scope_tasks/specs/core_trading/CORE-003_008_engine_reliability_design.md
- [x] CORE-004 Implement zero message loss guarantees using durable WAL and ack/retry semantics.
  - AC: Deterministic replay and fault-injection tests pass; p99 latency meets target.
- [x] CORE-005 Build in-memory order routing and dispatch with backpressure controls.
  - AC: Deterministic replay and fault-injection tests pass; p99 latency meets target.
- [x] CORE-006 Implement per-pair matching engine instances with independent scaling and lifecycle control.
  - AC: Deterministic replay and fault-injection tests pass; p99 latency meets target.
- [x] CORE-007 Implement crash recovery using memory-mapped persistence and snapshot restore.
  - AC: Deterministic replay and fault-injection tests pass; p99 latency meets target.
- [x] CORE-008 Implement hot restart validation to ensure book and positions match WAL events.
  - AC: Deterministic replay and fault-injection tests pass; p99 latency meets target.

## Order Book Architecture
- [x] CORE-009 Implement price-time priority (FIFO per price level) matching logic.
  - AC: Concurrency tests validate invariants; snapshots and checksums match.
  - Design draft (CORE-009..CORE-014): scope_tasks/specs/core_trading/CORE-009_014_order_book_architecture_design.md
- [x] CORE-010 Implement multi-level order book data structure with configurable depth.
  - AC: Concurrency tests validate invariants; snapshots and checksums match.
- [x] CORE-011 Implement lock-free or wait-free data structures for book updates.
  - AC: Concurrency tests validate invariants; snapshots and checksums match.
- [x] CORE-012 Implement book sharding and routing by trading pair.
  - AC: Concurrency tests validate invariants; snapshots and checksums match.
- [x] CORE-013 Implement persistence of order book state for crash recovery.
  - AC: Concurrency tests validate invariants; snapshots and checksums match.
- [x] CORE-014 Implement book snapshot creation and checksum verification.
  - AC: Concurrency tests validate invariants; snapshots and checksums match.

## Order Types
- [x] CORE-015 Implement market order execution and slippage protections.
  - AC: Simulation tests cover edge cases and no book invariants violated.
  - Design draft (CORE-015..CORE-031): scope_tasks/specs/core_trading/CORE-015_031_order_types_design.md
- [x] CORE-016 Implement limit order placement, matching, and resting behavior.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-017 Implement stop market order trigger evaluation and execution.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-018 Implement stop limit order trigger evaluation and order placement.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-019 Implement trailing stop order trigger updates and execution.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-020 Implement OCO order linkage and cancellation behavior.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-021 Implement iceberg order slicing, visibility, and replenishment.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-022 Implement TWAP order scheduling and execution slices.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-023 Implement VWAP order scheduling and execution slices.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-024 Implement fill-or-kill order execution and cancellation.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-025 Implement immediate-or-cancel order execution and cancellation.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-026 Implement good-till-cancelled order lifecycle handling.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-027 Implement good-till-date order expiration handling.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-028 Implement post-only order validation and rejection logic.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-029 Implement reduce-only order validation for derivatives.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-030 Implement bracket order creation and dependent order linkage.
  - AC: Simulation tests cover edge cases and no book invariants violated.
- [x] CORE-031 Implement scaled order generation across price intervals.
  - AC: Simulation tests cover edge cases and no book invariants violated.

## Order Modifiers
- [x] CORE-032 Implement hidden order handling for dark pool participation.
  - AC: Modifier enforcement verified with negative tests and audit logs.
  - Design draft (CORE-032..CORE-036): scope_tasks/specs/core_trading/CORE-032_036_order_modifiers_design.md
- [x] CORE-033 Implement minimum quantity enforcement and partial fill rules.
  - AC: Modifier enforcement verified with negative tests and audit logs.
- [x] CORE-034 Implement self-trade prevention (STP) modes and enforcement.
  - AC: Modifier enforcement verified with negative tests and audit logs.
- [x] CORE-035 Implement leverage parameter validation for derivatives orders.
  - AC: Modifier enforcement verified with negative tests and audit logs.
- [x] CORE-036 Implement margin mode (cross/isolated) validation on order entry.
  - AC: Modifier enforcement verified with negative tests and audit logs.

## Trade Execution
- [x] CORE-037 Implement atomic multi-leg execution with rollback on failure.
  - AC: Execution reports reconcile to audit log and position updates.
  - Design draft (CORE-037..CORE-041): scope_tasks/specs/core_trading/CORE-037_041_trade_execution_design.md
- [x] CORE-038 Implement partial fill tracking and remainder handling rules.
  - AC: Execution reports reconcile to audit log and position updates.
- [x] CORE-039 Implement trade ID generation (globally unique, monotonic).
  - AC: Execution reports reconcile to audit log and position updates.
- [x] CORE-040 Implement execution report generation with full audit trail.
  - AC: Execution reports reconcile to audit log and position updates.
- [x] CORE-041 Implement real-time position updates on trade execution.
  - AC: Execution reports reconcile to audit log and position updates.

## Pre-Trade Validation
- [x] CORE-042 Implement balance and margin sufficiency checks.
  - AC: Validation rejects are logged and covered by negative tests.
  - Design draft (CORE-042..CORE-047): scope_tasks/specs/core_trading/CORE-042_047_pre_trade_validation_design.md
- [x] CORE-043 Implement position limit enforcement.
  - AC: Validation rejects are logged and covered by negative tests.
- [x] CORE-044 Implement price band validation and circuit breaker checks.
  - AC: Validation rejects are logged and covered by negative tests.
- [x] CORE-045 Implement rate limit checks on order submission.
  - AC: Validation rejects are logged and covered by negative tests.
- [x] CORE-046 Implement account status verification (suspended, KYC tier).
  - AC: Validation rejects are logged and covered by negative tests.
- [x] CORE-047 Implement risk parameter checks on order entry.
  - AC: Validation rejects are logged and covered by negative tests.

## Market Data Engine - Real-Time Feeds
- [x] CORE-048 Implement L1 best bid/ask and last trade feed.
  - AC: Feed output matches book state and meets latency targets.
  - Design draft (CORE-048..CORE-052): scope_tasks/specs/core_trading/CORE-048_052_market_data_realtime_design.md
- [x] CORE-049 Implement L2 aggregated order book feed with configurable depth.
  - AC: Feed output matches book state and meets latency targets.
- [x] CORE-050 Implement L3 individual order update feed (premium).
  - AC: Feed output matches book state and meets latency targets.
- [x] CORE-051 Implement real-time trade stream feed.
  - AC: Feed output matches book state and meets latency targets.
- [x] CORE-052 Implement ticker feed with 24h stats, price change, volume.
  - AC: Feed output matches book state and meets latency targets.

## Market Data Engine - Historical Data
- [x] CORE-053 Implement candlestick generation for all required intervals.
  - AC: Backfills validated and queries match reference datasets.
  - Design draft (CORE-053..CORE-056): scope_tasks/specs/core_trading/CORE-053_056_market_data_historical_design.md
- [x] CORE-054 Implement historical trade storage and query APIs.
  - AC: Backfills validated and queries match reference datasets.
- [x] CORE-055 Implement order book snapshot storage and retrieval.
  - AC: Backfills validated and queries match reference datasets.
- [x] CORE-056 Implement aggregated statistics rollups for historical queries.
  - AC: Backfills validated and queries match reference datasets.

## Market Data Engine - Derived Data
- [x] CORE-057 Implement multi-source index price calculation.
  - AC: Calculations validated against reference data with monitoring.
  - Design draft (CORE-057..CORE-061): scope_tasks/specs/core_trading/CORE-057_061_market_data_derived_design.md
- [x] CORE-058 Implement mark price calculation for derivatives.
  - AC: Calculations validated against reference data with monitoring.
- [x] CORE-059 Implement funding rate calculation and publishing.
  - AC: Calculations validated against reference data with monitoring.
- [x] CORE-060 Implement open interest tracking and publishing.
  - AC: Calculations validated against reference data with monitoring.
- [x] CORE-061 Implement liquidation feed publishing.
  - AC: Calculations validated against reference data with monitoring.

## Testing and Performance
- [x] CORE-062 Implement deterministic simulation harness for replay testing.
  - AC: Tests run in CI with regression thresholds and gates.
  - Design draft (CORE-062..CORE-065): scope_tasks/specs/core_trading/CORE-062_065_testing_performance_design.md
- [x] CORE-063 Implement latency benchmarks and regression thresholds.
  - AC: Tests run in CI with regression thresholds and gates.
- [x] CORE-064 Implement fuzz tests for order matching edge cases.
  - AC: Tests run in CI with regression thresholds and gates.
- [x] CORE-065 Implement chaos tests for crash recovery and replay.
  - AC: Tests run in CI with regression thresholds and gates.
