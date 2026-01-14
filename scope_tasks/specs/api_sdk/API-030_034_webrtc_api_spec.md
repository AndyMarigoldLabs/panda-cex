# API-030 to API-034 WebRTC Streaming Specification

Status: Draft

## Purpose
Define WebRTC streaming for low latency market data and order updates.

## Goals
- Sub-millisecond delivery where possible.
- Entitlement gating and fallback paths.

## Non-Goals
- Browser UI implementation.

## Peer Connection (API-030)
- Signaling service and session management.

## Binary Protocol (API-031)
- Compact frames with sequence numbers (WAL event_seq).

## Entitlement Gating (API-032)
- Premium access controls and revocation.

## Streams (API-033, API-034)
- Market data and order updates sourced from publisher output rings with WAL replay on gaps.

## Failure Modes
- Connection failure: fallback to WebSocket.

## Test Plan
- Latency validation tests.
- Revocation and teardown tests.
