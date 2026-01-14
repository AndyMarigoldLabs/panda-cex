# CORE-062 to CORE-065 Testing and Performance Design

Status: Draft

## Purpose
Define testing strategy for deterministic replay, latency benchmarks, fuzzing, and chaos testing.

## Deterministic Simulation Harness (CORE-062)
- Replay WAL command stream with fixed seeds.
- Verify WAL event checksum matches baseline.

## Latency Benchmarks (CORE-063)
- Use CORE-002 harness parameters.
- CI gates on p99 latency and throughput.

## Fuzz Tests (CORE-064)
- Generate random order sequences and verify invariants:
  - No negative quantity
  - Price-time priority preserved
  - Books remain balanced

## Chaos Tests (CORE-065)
- Inject crashes during processing.
- Validate recovery via snapshot + replay.

## Failure Modes
- Non-deterministic outcomes flagged as test failures.
- Performance regression triggers CI failure.

## Test Plan
- Daily benchmark runs on stable hardware.
- Nightly fuzz and chaos suites.
