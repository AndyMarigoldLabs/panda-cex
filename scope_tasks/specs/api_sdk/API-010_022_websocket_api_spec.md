# API-010 to API-022 WebSocket API Specification

Status: Draft

## Purpose
Define WebSocket gateway, protocols, channels, and recovery behavior.

## Goals
- Low latency streaming with reconnect and sequence recovery.
- Support JSON and MessagePack.

## Non-Goals
- Client UI implementation.

## Gateway (API-010)
- Authenticated and public connections with rate limits.
- Order entry routes through per-pair sequencer; backpressure surfaces as rate-limit or reject when ring buffers are saturated.

## Protocols (API-011, API-012)
- MessagePack binary and JSON formats.

## Compression (API-013)
- Per-message deflate with size limits.

## Reconnect and Recovery (API-014)
- Sequence numbers (WAL event_seq) and snapshot plus delta recovery.

## Subscriptions (API-015)
- Fan-out with per-connection limits.

## Heartbeats (API-016)
- Ping-pong with timeout policy.

## Channels (API-017 to API-022)
- Order book, trade stream, ticker, user order updates, positions, balances.

## Failure Modes
- Sequence gap: force resync.
- Connection overload: backpressure or disconnect.

## Test Plan
- Sequence recovery tests.
- Compression and latency tests.
