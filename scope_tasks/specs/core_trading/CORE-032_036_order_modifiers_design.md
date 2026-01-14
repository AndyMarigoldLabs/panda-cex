# CORE-032 to CORE-036 Order Modifiers Design

Status: Draft

## Purpose
Define handling for order modifiers that alter visibility, execution, or validation.

## Hidden Orders (CORE-032)
- Hidden orders are not shown in L2 or public L3 feeds.
- Priority: visible orders at same price execute first; hidden orders then follow.
- Hidden order fills still emit execution events to the owner.

## Minimum Quantity (CORE-033)
- Enforce min_qty and min_notional at order entry.
- Partial fills below min_qty are rejected unless the remainder completes the order.
- For IOC or FOK, min_qty applies to immediate execution.

## Self-Trade Prevention (CORE-034)
- STP modes:
  - cancel_taker: cancel incoming order if it would self-trade.
  - cancel_maker: cancel resting order if it would self-trade.
  - cancel_both: cancel both orders, no trade.
  - decrement: reduce incoming order size by self-trade amount.
- STP enforced at match time using account_id comparison.

## Leverage Validation (CORE-035)
- Validate requested leverage against account tier and instrument limits.
- Enforce max leverage and maintenance margin requirements.
- Reject if leverage would exceed risk thresholds after the trade.

## Margin Mode Validation (CORE-036)
- Validate cross vs isolated mode per instrument.
- Ensure isolated margin allocation is sufficient for order size.
- Prevent mode changes when open orders exist for the instrument.

## Failure Modes
- Modifier conflict (post-only + market) results in rejection.
- Inconsistent margin or leverage parameters result in rejection with reason code.

## Test Plan
- Negative tests for each modifier.
- STP mode tests for all outcomes.
- Min quantity edge cases for partial fills.
