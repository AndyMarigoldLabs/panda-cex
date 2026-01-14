# INFRA-012 to INFRA-018 Scalability Specification

Status: Draft

## Purpose
Define scaling strategies for APIs, matching, storage, and network.

## Goals
- Predictable scaling under peak loads.

## Non-Goals
- Capacity procurement.

## Scaling Controls
- Horizontal scaling for API servers (INFRA-012).
- Order book sharding by pair (INFRA-013).
- Partitioned databases for hot paths (INFRA-014).
- Distributed caching layers (INFRA-015).
- Vertical scaling profiles for matching nodes (INFRA-016).
- Per-pair sequencer + engine pinned to core; scale by pair count per host.
- NVMe storage provisioning (INFRA-017).
- 10Gbps network provisioning (INFRA-018).

## Failure Modes
- Hot shard overload: rebalance and throttle.

## Test Plan
- Load and stress tests.
- Autoscaling trigger validation.
