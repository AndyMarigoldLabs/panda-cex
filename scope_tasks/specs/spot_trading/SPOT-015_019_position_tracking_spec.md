# SPOT-015 to SPOT-019 Spot Position Tracking Specification

Status: Draft

## Purpose
Define real-time PnL, average price, cost basis, and portfolio analytics for spot holdings.

## Goals
- Accurate PnL and cost basis reporting.
- Support multiple accounting methods where required.

## Non-Goals
- Tax reporting beyond cost basis tracking.

## Real-Time PnL (SPOT-015)
- Update PnL on trade events and price changes.

## Average Entry Price (SPOT-016)
- Weighted average of fills per asset.

## Cost Basis (SPOT-017)
- Support FIFO and average cost methods.

## Unrealized/Realized Gains (SPOT-018)
- Track realized gains on sells and unrealized on holdings.

## Portfolio Analytics (SPOT-019)
- Provide allocation, performance, and risk metrics.

## Failure Modes
- Missing market data: use last known price and flag stale.

## Test Plan
- PnL calculation tests with sample trades.
- Cost basis method comparisons.
