# API-035 to API-038 FIX Protocol Specification

Status: Draft

## Purpose
Define FIX session support, order entry, market data, and drop copy.

## Goals
- FIX 4.4 and 5.0 compatibility.
- Reliable session recovery and replay.

## Non-Goals
- Institutional onboarding process.

## Sessions (API-035)
- Logon, heartbeat, sequence reset, and recovery.

## Order Entry (API-036)
- New order, cancel, and replace flows.
- Commands are sequenced per pair; backpressure surfaces as reject when the ring is saturated.

## Market Data (API-037)
- Subscriptions for book and trades.

## Drop Copy (API-038)
- Trade and order event copy for institutions.
- Sequence numbers align with WAL event_seq for replay and recovery.

## Failure Modes
- Sequence gap: session reset and replay.

## Test Plan
- FIX conformance tests.
- Session recovery tests.
