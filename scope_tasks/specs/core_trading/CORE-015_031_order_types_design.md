# CORE-015 to CORE-031 Order Types Design

Status: Draft

## Purpose
Define behavior and edge cases for all supported order types.

## Common Rules
- Matching engine validates order fields, then routes to type-specific handler.
- Price-time priority applies to resting orders.
- All fills emit TradeExecuted and Order* events in deterministic order.
- Time-in-force (TIF) values: GTC, GTD, IOC, FOK.
- Order expiration uses engine time; expiration events emit before new commands at the same sequence.

## Order Type Behaviors
### Market (CORE-015)
- Execute immediately against best available prices.
- Optional slippage limit or max price deviation; reject if limit exceeded.
- Any unfilled remainder is canceled.

### Limit (CORE-016)
- If crosses spread, match immediately; remainder rests on book.
- Post-only flag handled in CORE-028.

### Stop Market (CORE-017)
- Stop trigger evaluated against trigger price (last trade for spot, mark for derivatives).
- When triggered, submit market order with original size.

### Stop Limit (CORE-018)
- When triggered, submit limit order with stop price and limit price fields.

### Trailing Stop (CORE-019)
- Track highest (sell) or lowest (buy) price since activation.
- Trigger updates on price movement; when hit, submit market or limit per config.

### OCO (CORE-020)
- Two linked orders; when one fills or triggers, the other is canceled.
- Link managed atomically within the engine.

### Iceberg (CORE-021)
- Visible slice rests on book; hidden reserve replenishes when slice fills.
- Replenishment retains original time priority only if configured; default resets time priority.

### TWAP (CORE-022)
- Split order into slices over time window.
- Scheduler submits child limit or market orders at fixed intervals.
- Unfilled remainder handled per policy (cancel or final sweep).

### VWAP (CORE-023)
- Slice sizing based on historical or real-time volume profile.
- Execution windows adjust to volume; backfill if volume lags.

### Fill-or-Kill (CORE-024)
- Must fill entire quantity immediately; otherwise cancel.
- No partial fills remain.

### Immediate-or-Cancel (CORE-025)
- Fill what is immediately available, cancel remainder.

### Good-Till-Cancelled (CORE-026)
- Remains on book until filled or canceled.

### Good-Till-Date (CORE-027)
- Expires at specified time; engine emits OrderExpired.

### Post-Only (CORE-028)
- If order would cross, reject.
- Otherwise rest on book with maker intent.

### Reduce-Only (CORE-029)
- Order size capped to reduce existing position only.
- If no position or increase would occur, reject or reduce size to zero.

### Bracket (CORE-030)
- Parent entry order with attached take-profit and stop-loss.
- Child orders activate only after parent fill.
- Child orders are OCO-linked.

### Scaled (CORE-031)
- Generate multiple limit orders across price range.
- Prices and sizes distributed linearly or per curve profile.

## Failure Modes
- Invalid trigger prices or time windows result in rejection.
- OCO or bracket linkage failure halts submission and emits rejection.

## Test Plan
- Simulation tests for each type with edge cases.
- Invariant checks: no order type violates book ordering or balance rules.
- Trigger tests with price gaps and partial fills.
