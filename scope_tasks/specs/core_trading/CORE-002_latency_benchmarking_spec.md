# CORE-002 Latency Budget and Benchmarking Harness

Status: Draft

## Purpose
Define a latency budget and benchmarking harness capable of validating 5M+ ops/sec throughput and sub-100us p99 matching latency for the matching engine.

## Goals
- Clear end-to-end latency budget across ingress, validation, matching, and WAL logging.
- Repeatable, deterministic performance benchmarks with regression gates.
- Minimal runtime overhead to avoid skewing measurements.
- Support for both single-pair and multi-pair scaling tests.

## Non-Goals
- Full production monitoring/observability setup.
- Network-level benchmarks outside the engine boundary.
- Capacity planning for all downstream services.

## Latency Budget (Target p99, steady state)
| Stage | Budget (p99) | Notes |
|-------|-------------:|------|
| Ingress decode + auth | 150us | Gateway parsing, auth, rate limit |
| Pre-trade validation | 150us | Balance, limits, status checks |
| Sequencer + ring enqueue | 50us | Assign command_seq, SPSC write |
| Matching engine | 100us | Target per command |
| WAL append (command + events) | 200us | Memory-mapped append |
| Publish (market data/user ack) | 200us | L1/L2 publish + user ack |
| Total (gateway to first event) | 1ms | End-to-end target |

Notes:
- Matching engine must hit 100us p99 for core command processing.
- Overall p99 target remains <= 1ms from gateway ingress to first engine event.
- Budget assumes colocated services and low-latency storage.

## Throughput Targets
- 5M+ ops/sec aggregate across pairs.
- 500k+ ops/sec per hot pair (configurable).
- Sustained 15 minutes without p99 regression > 20%.

## Benchmarking Harness Requirements
1. Deterministic load generator
   - Fixed seeds, reproducible order streams.
   - Configurable order type mix and book depth.
2. Isolated matching engine runner
   - CPU pinning and isolated cores where supported.
   - Optional in-memory WAL for baseline vs durable WAL for real run.
3. High-resolution timing
   - Monotonic clock, per-command timestamps at ingress and emit.
   - Percentile reporting (p50, p90, p95, p99, p99.9).
4. Resource telemetry capture
   - CPU utilization, context switches, memory usage, GC pauses (if any).
5. Regression gates
   - Fails CI if p99 exceeds thresholds by > 10% or throughput < target.

## Benchmark Scenarios
1. Baseline single pair
   - Limit order placement + cancels, no trades.
2. Trade-heavy
   - 80% taker orders crossing top of book.
3. Mixed order types
   - Limit, market, cancel, amend in a fixed ratio.
4. Multi-pair scaling
   - 1, 10, 100, 1000 pairs with independent instances.
5. Recovery warmup
   - Replay from snapshot then run steady-state throughput.

## Metrics to Record
- Command latency percentiles (ingress to event emit).
- Matching latency percentiles (engine internal).
- Throughput (ops/sec, trades/sec).
- Queue depth/backpressure indicators.
- CPU, memory, and allocation rates.

## Failure Modes and Expected Behavior
- Saturation: throughput drops gracefully; latency rises with backpressure.
- Clock skew: monotonic clocks only; wall clock ignored for ordering.
- GC/allocator spikes: flagged if p99.9 > 2x target.
- WAL append bottleneck: isolate log I/O impact by toggling durable mode.

## Test Plan
1. Harness validation
   - Run baseline on two machines; results within 5% variance.
2. Regression tests
   - CI gate on p99 latency and ops/sec thresholds.
3. Stress tests
   - 2x target load to validate backpressure behavior.
4. Profiling runs
   - Flamegraphs to identify hotspots for further optimization.

## Open Questions
- Durable WAL implementation for benchmark (in-memory WAL vs memory-mapped WAL).
- CI hardware targets to enforce consistent performance results.
- Order mix distribution for representative production load.
