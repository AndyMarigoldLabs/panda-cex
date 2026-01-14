# RISK-006 to RISK-010 Price Protection Specification

Status: Draft

## Purpose
Define price protection mechanisms for extreme moves and invalid orders.

## Goals
- Protect markets from fat finger and runaway orders.
- Provide auction mechanisms for extreme moves.

## Non-Goals
- Matching engine implementation details.

## Controls
- Price band reference calculations (RISK-006).
- Order price validation against bands (RISK-007).
- Market order slippage protection (RISK-008).
- Fat finger thresholds (RISK-009).
- Auction mechanisms for extreme moves (RISK-010).

## Failure Modes
- Reference feed outage: fail closed and halt.

## Test Plan
- Stress tests for band and slippage triggers.
- Auction activation tests.
