# CORE-037 to CORE-041 Trade Execution Design

Status: Draft

## Purpose
Define execution processing, trade ID generation, reporting, and position updates.

## Execution Pipeline
1. Matching engine produces TradeExecuted events.
2. Post-trade processor applies fees and updates positions.
3. Execution reports are generated and published to clients.

## Atomic Multi-Leg Execution (CORE-037)
- Multi-leg orders (OCO, bracket) execute within a single engine command.
- If any leg fails validation, all legs are rolled back before event emit.
- WAL event stream records the final atomic outcome.

## Partial Fills (CORE-038)
- Track remaining_qty and cumulative_filled per order.
- Emit OrderPartiallyFilled events for each fill.
- Final fill emits OrderFilled.

## Trade ID Generation (CORE-039)
- Use per-engine monotonic sequence with pair prefix.
- Trade IDs are unique and time-orderable.

## Execution Reports (CORE-040)
- Include order_id, trade_id, price, quantity, fees, side, maker or taker, event_seq.
- Reports are derived directly from WAL events to ensure audit parity.

## Position Updates (CORE-041)
- Position service consumes events in order.
- Updates are idempotent and keyed by trade_id.
- Real-time updates are broadcast after persistence.

## Failure Modes
- Post-trade processor lag: positions may be eventual but consistent.
- Duplicate event delivery handled by trade_id idempotency.
- Fee calculation failure triggers alert and halts processing for the pair.

## Test Plan
- Reconciliation between WAL events and execution reports.
- Partial fill sequences with cancels and amendments.
- Multi-leg atomicity tests with failure injection.
