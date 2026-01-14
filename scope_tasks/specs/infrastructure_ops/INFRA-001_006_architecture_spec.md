# INFRA-001 to INFRA-006 Architecture Overview Specification

Status: Draft

## Purpose
Define service boundaries, gateway routing, and the event backbone.

## Goals
- Clear service ownership and API routing.
- Consistent gateway behavior across protocols.

## Non-Goals
- Detailed service implementations.

## Service Boundaries (INFRA-001)
- Account, wallet, trading, market data, risk, and support services.

## Gateways (INFRA-002 to INFRA-004)
- REST, WebSocket, and gRPC gateways with shared auth and rate limits.
- Gateway layer includes a per-pair sequencer that assigns command_seq and
  writes to SPSC rings feeding matching engines.

## Service Skeletons (INFRA-005)
- Standard health checks, metrics, and auth middleware.

## Event Backbone (INFRA-006)
- Kafka as event streaming backbone with topic taxonomy.
- Matching engine uses a memory-mapped WAL and output ring buffers for
  low-latency, per-pair event delivery before Kafka fan-out.

## Failure Modes
- Gateway outage: failover to standby.

## Test Plan
- Routing tests and health checks.
- Event publishing smoke tests.
