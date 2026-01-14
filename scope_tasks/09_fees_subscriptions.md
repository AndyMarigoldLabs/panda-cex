# Fees, Subscriptions, and Referrals

## Trading Fees
- [x] FEE-001 Implement spot fee tier model and thresholds.
  - AC: Implemented with tests and validation.
  - Spec draft (FEE-001..FEE-004): scope_tasks/specs/fees_subscriptions/FEE-001_004_trading_fees_spec.md
- [x] FEE-002 Implement spot maker/taker fee calculation by tier.
  - AC: Implemented with tests and validation.
- [x] FEE-003 Implement futures fee tier model and thresholds.
  - AC: Implemented with tests and validation.
- [x] FEE-004 Implement futures maker/taker fee calculation by tier.
  - AC: Implemented with tests and validation.

## Fee Discounts
- [x] FEE-005 Implement PANDA holding discount eligibility.
  - AC: Implemented with tests and validation.
  - Spec draft (FEE-005..FEE-009): scope_tasks/specs/fees_subscriptions/FEE-005_009_fee_discounts_spec.md
- [x] FEE-006 Implement PANDA fee payment discount (25 percent).
  - AC: Implemented with tests and validation.
- [x] FEE-007 Implement referral rebate discounts.
  - AC: Implemented with tests and validation.
- [x] FEE-008 Implement VIP tier upgrade workflows.
  - AC: Implemented with tests and validation.
- [x] FEE-009 Implement promotional campaign discount rules.
  - AC: Implemented with tests and validation.

## Subscription Tiers
- [x] FEE-010 Implement subscription tier model (Basic, Silver, Gold, Platinum, Institutional).
  - AC: Implemented with tests and validation.
  - Spec draft (FEE-010..FEE-017): scope_tasks/specs/fees_subscriptions/FEE-010_017_subscription_tiers_spec.md
- [x] FEE-011 Implement subscription billing and renewal cycles.
  - AC: Implemented with tests and validation.
- [x] FEE-012 Implement tier-based fee discounts.
  - AC: Implemented with tests and validation.
- [x] FEE-013 Implement tier-based API rate limit overrides.
  - AC: Implemented with tests and validation.
- [x] FEE-014 Implement priority withdrawal handling for paid tiers.
  - AC: Implemented with tests and validation.
- [x] FEE-015 Implement advanced analytics access gating.
  - AC: Implemented with tests and validation.
- [x] FEE-016 Implement early access feature flags per tier.
  - AC: Implemented with tests and validation.
- [x] FEE-017 Implement account manager assignment workflow for Platinum/Institutional.
  - AC: Implemented with tests and validation.

## Referral Program
- [x] FEE-018 Implement referral attribution model with lifetime tracking.
  - AC: Implemented with tests and validation.
  - Spec draft (FEE-018..FEE-022): scope_tasks/specs/fees_subscriptions/FEE-018_022_referral_program_spec.md
- [x] FEE-019 Implement multi-tier referral tree up to 3 levels.
  - AC: Implemented with tests and validation.
- [x] FEE-020 Implement referral fee share calculation.
  - AC: Implemented with tests and validation.
- [x] FEE-021 Implement referee fee discount application.
  - AC: Implemented with tests and validation.
- [x] FEE-022 Implement referral dashboard data service.
  - AC: Implemented with tests and validation.

## Fee Settlement and Reporting
- [x] FEE-023 Define fee posting rules and ledger account mapping (spot, futures, funding, liquidation).
  - AC: Mapping documented and approved by finance with versioning.
  - Spec draft (FEE-023..FEE-028): scope_tasks/specs/fees_subscriptions/FEE-023_028_fee_settlement_reporting_spec.md
- [x] FEE-024 Implement fee posting pipeline with idempotency and retries.
  - AC: Pipeline posts exactly once with retry/backoff and tests.
- [x] FEE-025 Implement fee reconciliation reports and variance alerts.
  - AC: Daily reports and variance alerts configured with thresholds.
- [x] FEE-026 Implement subscription invoice generation and billing receipts.
  - AC: Invoices generated on schedule with receipts stored.
- [x] FEE-027 Implement subscription proration, credits, and refunds.
  - AC: Upgrade/downgrade scenarios tested with correct proration.
- [x] FEE-028 Implement fee revenue reporting exports for finance.
  - AC: Scheduled exports reconcile to ledger totals.
