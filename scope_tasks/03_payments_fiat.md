# Payment and Fiat Gateway

## Deposit Methods - Bank Transfers
- [x] PAY-001 Implement ACH deposit flow (standard 3-5 days).
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.
  - Spec draft (PAY-001..PAY-008): scope_tasks/specs/payments_fiat/PAY-001_008_bank_transfers_spec.md
- [x] PAY-002 Implement ACH same-day deposit flow.
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.
- [x] PAY-003 Implement domestic wire deposit flow.
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.
- [x] PAY-004 Implement international wire deposit flow.
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.
- [x] PAY-005 Implement SEPA deposit flow.
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.
- [x] PAY-006 Implement Faster Payments deposit flow.
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.
- [x] PAY-007 Implement SWIFT deposit flow.
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.
- [x] PAY-008 Implement local bank transfer adapters per jurisdiction.
  - AC: End-to-end sandbox tests cover success/failure; ledger postings and reconciliation verified.

## Deposit Methods - Card Payments
- [x] PAY-009 Implement credit card deposit flow (Visa/Mastercard/Amex/Discover).
  - AC: Card gateway tests pass (auth/capture/decline) with ledger reconciliation.
  - Spec draft (PAY-009..PAY-013): scope_tasks/specs/payments_fiat/PAY-009_013_card_payments_spec.md
- [x] PAY-010 Implement debit card deposit flow.
  - AC: Card gateway tests pass (auth/capture/decline) with ledger reconciliation.
- [x] PAY-011 Implement virtual card deposit flow.
  - AC: Card gateway tests pass (auth/capture/decline) with ledger reconciliation.
- [x] PAY-012 Implement 3D Secure authentication step for card deposits.
  - AC: 3DS challenge/redirect flows tested with issuer simulators and failures handled.
- [x] PAY-013 Integrate fraud scoring service for card deposits.
  - AC: Fraud scoring integrated with threshold tuning and fallback handling.

## Deposit Methods - Digital Wallets
- [x] PAY-014 Implement PayPal deposit integration.
  - AC: Provider sandbox tests pass with webhook handling and reconciliation.
  - Spec draft (PAY-014..PAY-019): scope_tasks/specs/payments_fiat/PAY-014_019_digital_wallets_spec.md
- [x] PAY-015 Implement Apple Pay deposit integration.
  - AC: Provider sandbox tests pass with webhook handling and reconciliation.
- [x] PAY-016 Implement Google Pay deposit integration.
  - AC: Provider sandbox tests pass with webhook handling and reconciliation.
- [x] PAY-017 Implement Samsung Pay deposit integration.
  - AC: Provider sandbox tests pass with webhook handling and reconciliation.
- [x] PAY-018 Implement Venmo deposit integration (US).
  - AC: Provider sandbox tests pass with webhook handling and reconciliation.
- [x] PAY-019 Implement Cash App deposit integration (US).
  - AC: Provider sandbox tests pass with webhook handling and reconciliation.

## Deposit Methods - Alternative
- [x] PAY-020 Implement bank linking via Plaid/MX/Yodlee (if selected).
  - AC: Provider integration tested with error flows and account verification.
  - Spec draft (PAY-020..PAY-024): scope_tasks/specs/payments_fiat/PAY-020_024_alternative_deposits_spec.md
- [x] PAY-021 Implement Open Banking (EU PSD2) deposit flow.
  - AC: Provider integration tested with error flows and account verification.
- [x] PAY-022 Implement prepaid card deposit support.
  - AC: Provider integration tested with error flows and account verification.
- [x] PAY-023 Implement gift card deposit flow with restrictions.
  - AC: Provider integration tested with error flows and account verification.
- [x] PAY-024 Implement P2P marketplace deposit flow.
  - AC: Provider integration tested with error flows and account verification.

## Deposit Methods - Crypto
- [x] PAY-025 Implement on-chain deposit detection for supported assets.
  - AC: Deposits detected across confirmation rules and reorg tests with audit logs.
  - Spec draft (PAY-025..PAY-029): scope_tasks/specs/payments_fiat/PAY-025_029_crypto_deposits_spec.md
- [x] PAY-026 Implement HD wallet deposit address generation.
  - AC: Deposits detected across confirmation rules and reorg tests with audit logs.
- [x] PAY-027 Implement confirmation threshold rules per asset and amount.
  - AC: Deposits detected across confirmation rules and reorg tests with audit logs.
- [x] PAY-028 Implement memo/tag handling for XRP/XLM/etc.
  - AC: Memo/tag handling tested with mis-tag and missing-tag cases.
- [x] PAY-029 Implement smart contract deposit detection for token standards.
  - AC: Deposits detected across confirmation rules and reorg tests with audit logs.

## Withdrawal Methods - Fiat
- [x] PAY-030 Implement ACH withdrawal flow.
  - AC: Payouts tested end-to-end with approvals, reversals, and reconciliation.
  - Spec draft (PAY-030..PAY-036): scope_tasks/specs/payments_fiat/PAY-030_036_fiat_withdrawals_spec.md
- [x] PAY-031 Implement wire withdrawal flow.
  - AC: Payouts tested end-to-end with approvals, reversals, and reconciliation.
- [x] PAY-032 Implement SEPA withdrawal flow.
  - AC: Payouts tested end-to-end with approvals, reversals, and reconciliation.
- [x] PAY-033 Implement Faster Payments withdrawal flow.
  - AC: Payouts tested end-to-end with approvals, reversals, and reconciliation.
- [x] PAY-034 Implement direct-to-debit card payouts (Visa Direct/Mastercard Send).
  - AC: Payouts tested end-to-end with approvals, reversals, and reconciliation.
- [x] PAY-035 Implement PayPal withdrawal flow.
  - AC: Payouts tested end-to-end with approvals, reversals, and reconciliation.
- [x] PAY-036 Implement check-by-mail withdrawal flow.
  - AC: Payouts tested end-to-end with approvals, reversals, and reconciliation.

## Withdrawal Methods - Crypto
- [x] PAY-037 Implement on-chain crypto withdrawal flow.
  - AC: Withdrawals signed/broadcast with failure handling and ledger updates.
  - Spec draft (PAY-037..PAY-042): scope_tasks/specs/payments_fiat/PAY-037_042_crypto_withdrawals_spec.md
- [x] PAY-038 Implement network fee estimation service per chain.
  - AC: Fee estimates validated across networks with fallback handling.
- [x] PAY-039 Implement withdrawal address validation per asset.
  - AC: Address validation tested with invalid formats and checksum cases.
- [x] PAY-040 Implement withdrawal address book management.
  - AC: Address book CRUD audited with allowlist enforcement.
- [x] PAY-041 Implement withdrawal locks for new addresses.
  - AC: New-address locks enforced with notifications and audit logs.
- [x] PAY-042 Implement large withdrawal review workflow.
  - AC: Large withdrawals route to manual review with SLA and audit logs.

## Withdrawal Controls
- [x] PAY-043 Implement daily and monthly withdrawal limits by tier.
  - AC: Limits enforced at API and execution layers with alerts and audit logs.
  - Spec draft (PAY-043..PAY-047): scope_tasks/specs/payments_fiat/PAY-043_047_withdrawal_controls_spec.md
- [x] PAY-044 Implement per-transaction limits by tier and method.
  - AC: Limits enforced at API and execution layers with alerts and audit logs.
- [x] PAY-045 Implement cooling periods for newly added addresses.
  - AC: Limits enforced at API and execution layers with alerts and audit logs.
- [x] PAY-046 Implement manual review thresholds and queue.
  - AC: Limits enforced at API and execution layers with alerts and audit logs.
- [x] PAY-047 Implement suspicious activity hold workflow.
  - AC: Limits enforced at API and execution layers with alerts and audit logs.

## Payment Processing
- [x] PAY-048 Implement real-time balance updates for deposits and withdrawals.
  - AC: Balance updates are atomic and reconcile to ledger.
  - Spec draft (PAY-048..PAY-053): scope_tasks/specs/payments_fiat/PAY-048_053_payment_processing_spec.md
- [x] PAY-049 Implement idempotency keys for all payment operations.
  - AC: Duplicate requests deduped; no double-posting in tests.
- [x] PAY-050 Implement automatic retries with exponential backoff.
  - AC: Retry/backoff tested with idempotent safety guarantees.
- [x] PAY-051 Implement reconciliation engine for fiat and crypto flows.
  - AC: Reconciliation matches ledger with exception routing and alerts.
- [x] PAY-052 Implement chargeback handling workflow.
  - AC: Chargeback lifecycle supported with evidence tracking and ledger adjustments.
- [x] PAY-053 Implement refund processing workflow.
  - AC: Refunds processed with ledger reversals and notifications.

## Fee Structure
- [x] PAY-054 Implement deposit fee calculation by method.
  - AC: Fee calculations match schedule with rounding tests and audit logs.
  - Spec draft (PAY-054..PAY-057): scope_tasks/specs/payments_fiat/PAY-054_057_fee_structure_spec.md
- [x] PAY-055 Implement withdrawal fee calculation (fixed + network).
  - AC: Fee calculations match schedule with rounding tests and audit logs.
- [x] PAY-056 Implement currency conversion fee calculation.
  - AC: Fee calculations match schedule with rounding tests and audit logs.
- [x] PAY-057 Implement express processing fee calculation.
  - AC: Fee calculations match schedule with rounding tests and audit logs.

## Reconciliation Detail
- [x] PAY-058 Implement bank statement ingestion (SFTP/API) and parsing.
  - AC: Ingestion supports retries, format validation, and checksum checks.
  - Spec draft (PAY-058..PAY-062): scope_tasks/specs/payments_fiat/PAY-058_062_reconciliation_detail_spec.md
- [x] PAY-059 Implement fiat reconciliation matching rules and exception queue.
  - AC: Matching rules documented; exceptions routed with SLA and audit logs.
- [x] PAY-060 Implement on-chain reconciliation and sweep matching.
  - AC: Reorg-safe reconciliation with mismatch alerts and audit logs.
- [x] PAY-061 Implement ledger reconciliation reports by rail.
  - AC: Reports reconcile to ledger and are reviewable by finance.
- [x] PAY-062 Implement discrepancy workflow with approvals and adjustments.
  - AC: Adjustments require approvals with audit trail and dual control.
