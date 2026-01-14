# CORE-057 to CORE-061 Market Data Engine - Derived Data

Status: Draft

## Purpose
Define derived data calculations for index price, mark price, funding, open interest, and liquidation feeds.

## Index Price (CORE-057)
- Aggregate from multiple venues with outlier filtering.
- Weight by liquidity and update at fixed interval.

## Mark Price (CORE-058)
- Use index price plus funding basis or fair value model.
- Apply clamping to prevent spikes.

## Funding Rate (CORE-059)
- Compute based on premium index and interest rate.
- Publish prediction and actual funding at each interval.

## Open Interest (CORE-060)
- Track net open positions per instrument.
- Update on every trade, publish periodic snapshots.

## Liquidation Feed (CORE-061)
- Emit liquidation events with instrument, size, price, and side.
- Derived from forced liquidation executions.

## Failure Modes
- Index source outage: remove venue and renormalize weights.
- Anomalous data: exclude outliers beyond threshold.

## Test Plan
- Validate calculations against reference datasets.
- Scenario tests with missing venues and price spikes.
