# Spot Trading

## Trading Pair Configuration
- [x] SPOT-001 Implement trading pair registry with base/quote asset model.
  - AC: Implemented with tests and validation.
  - Spec draft (SPOT-001..SPOT-007): scope_tasks/specs/spot_trading/SPOT-001_007_pair_configuration_spec.md
- [x] SPOT-002 Implement tick size configuration per pair.
  - AC: Implemented with tests and validation.
- [x] SPOT-003 Implement lot size configuration per pair.
  - AC: Implemented with tests and validation.
- [x] SPOT-004 Implement minimum notional value enforcement.
  - AC: Implemented with tests and validation.
- [x] SPOT-005 Implement maximum order size enforcement.
  - AC: Implemented with tests and validation.
- [x] SPOT-006 Implement price band configuration per pair.
  - AC: Implemented with tests and validation.
- [x] SPOT-007 Implement pair category tagging (BTC, ETH, stablecoin, fiat, innovation).
  - AC: Implemented with tests and validation.

## Order Management
- [x] SPOT-008 Implement spot order placement endpoints.
  - AC: Implemented with tests and validation.
  - Spec draft (SPOT-008..SPOT-014): scope_tasks/specs/spot_trading/SPOT-008_014_order_management_spec.md
- [x] SPOT-009 Implement order modification endpoints and validations.
  - AC: Implemented with tests and validation.
- [x] SPOT-010 Implement order cancellation endpoints and idempotency.
  - AC: Implemented with tests and validation.
- [x] SPOT-011 Implement bulk order operations (place/modify/cancel).
  - AC: Implemented with tests and validation.
- [x] SPOT-012 Implement order history with filtering and pagination.
  - AC: Implemented with tests and validation.
- [x] SPOT-013 Implement open orders dashboard data service.
  - AC: Implemented with tests and validation.
- [x] SPOT-014 Implement order fill notifications (web, mobile, API).
  - AC: Implemented with tests and validation.

## Position Tracking
- [x] SPOT-015 Implement real-time PnL calculation for spot holdings.
  - AC: Implemented with tests and validation.
  - Spec draft (SPOT-015..SPOT-019): scope_tasks/specs/spot_trading/SPOT-015_019_position_tracking_spec.md
- [x] SPOT-016 Implement average entry price tracking per asset.
  - AC: Implemented with tests and validation.
- [x] SPOT-017 Implement cost basis tracking and accounting method support.
  - AC: Implemented with tests and validation.
- [x] SPOT-018 Implement unrealized and realized gain tracking.
  - AC: Implemented with tests and validation.
- [x] SPOT-019 Implement portfolio analytics endpoints.
  - AC: Implemented with tests and validation.

## Trading Pair Lifecycle
- [x] SPOT-020 Define trading pair listing policy and required metadata.
  - AC: Policy doc approved and metadata schema defined.
  - Spec draft (SPOT-020..SPOT-025): scope_tasks/specs/spot_trading/SPOT-020_025_pair_lifecycle_spec.md
- [x] SPOT-021 Implement pair listing request and approval workflow.
  - AC: Workflow captures approvals with audit logs.
- [x] SPOT-022 Implement launch checklist gating and configuration rollout.
  - AC: Checklist gating enforced and rollout status tracked.
- [x] SPOT-023 Implement delisting process (halt, cancel orders, notice).
  - AC: Orders cancelled, trading halted, notices sent.
- [x] SPOT-024 Implement maintenance window scheduling and trading halt notices.
  - AC: Maintenance schedules trigger notices and halts on time.
- [x] SPOT-025 Implement pair parameter change audit logs and versioning.
  - AC: Parameter changes versioned with audit history.
