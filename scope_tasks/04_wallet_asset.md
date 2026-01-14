# Wallet and Asset Management

## Wallet Architecture - Types
- [x] WAL-001 Design wallet tiering (hot, warm, cold, vault) and access policies.
  - AC: Tier access controls enforced; runbooks approved and audit logs verified.
  - Spec draft (WAL-001..WAL-005): scope_tasks/specs/wallet_asset/WAL-001_005_wallet_architecture_spec.md
- [x] WAL-002 Implement hot wallet services for automated operations.
  - AC: Tier access controls enforced; runbooks approved and audit logs verified.
- [x] WAL-003 Implement warm wallet approval workflow.
  - AC: Tier access controls enforced; runbooks approved and audit logs verified.
- [x] WAL-004 Implement cold wallet operational procedures and tooling.
  - AC: Tier access controls enforced; runbooks approved and audit logs verified.
- [x] WAL-005 Implement vault storage with time-locked controls.
  - AC: Tier access controls enforced; runbooks approved and audit logs verified.

## Wallet Security Measures
- [x] WAL-006 Implement multi-signature policies per asset and amount.
  - AC: Key controls tested; approvals logged; recovery drill completed.
  - Spec draft (WAL-006..WAL-011): scope_tasks/specs/wallet_asset/WAL-006_011_wallet_security_spec.md
- [x] WAL-007 Integrate HSM for hot wallet key storage.
  - AC: Key controls tested; approvals logged; recovery drill completed.
- [x] WAL-008 Implement TSS/MPC signing for supported chains.
  - AC: Key controls tested; approvals logged; recovery drill completed.
- [x] WAL-009 Implement geographic key distribution and quorum rules.
  - AC: Key controls tested; approvals logged; recovery drill completed.
- [x] WAL-010 Implement key rotation procedures and audit logging.
  - AC: Key controls tested; approvals logged; recovery drill completed.
- [x] WAL-011 Implement Shamir secret sharing for recovery procedures.
  - AC: Key controls tested; approvals logged; recovery drill completed.

## Wallet Operations
- [x] WAL-012 Implement automated hot wallet rebalancing rules.
  - AC: Operational workflows tested with alerts, rollback, and audit logs.
  - Spec draft (WAL-012..WAL-016): scope_tasks/specs/wallet_asset/WAL-012_016_wallet_operations_spec.md
- [x] WAL-013 Implement sweep transactions and UTXO consolidation.
  - AC: Operational workflows tested with alerts, rollback, and audit logs.
- [x] WAL-014 Implement UTXO management policies for UTXO chains.
  - AC: Operational workflows tested with alerts, rollback, and audit logs.
- [x] WAL-015 Implement gas management service for EVM chains.
  - AC: Operational workflows tested with alerts, rollback, and audit logs.
- [x] WAL-016 Implement nonce management for account-based chains.
  - AC: Operational workflows tested with alerts, rollback, and audit logs.

## Supported Assets
- [x] WAL-017 Define supported asset registry and metadata schema.
  - AC: Spec versioned, reviewed by security, and test plan approved.
  - Spec draft (WAL-017..WAL-023): scope_tasks/specs/wallet_asset/WAL-017_023_supported_assets_spec.md
- [x] WAL-018 Implement support for major cryptocurrencies (BTC, ETH, etc.).
  - AC: Asset support verified on testnet with deposit/withdraw tests and risk approval.
- [x] WAL-019 Implement support for stablecoins (USDT, USDC, DAI, etc.).
  - AC: Asset support verified on testnet with deposit/withdraw tests and risk approval.
- [x] WAL-020 Implement support for DeFi tokens and L2 tokens.
  - AC: Asset support verified on testnet with deposit/withdraw tests and risk approval.
- [x] WAL-021 Implement NFT custody support (no trading initially).
  - AC: Asset support verified on testnet with deposit/withdraw tests and risk approval.
- [x] WAL-022 Implement fiat currency wallet support (USD, EUR, GBP, etc.).
  - AC: Asset support verified on testnet with deposit/withdraw tests and risk approval.
- [x] WAL-023 Implement tokenized precious metals support.
  - AC: Asset support verified on testnet with deposit/withdraw tests and risk approval.

## Per-Asset Configuration
- [x] WAL-024 Implement minimum deposit and withdrawal limits per asset.
  - AC: Config changes audited; enforcement verified with negative tests.
  - Spec draft (WAL-024..WAL-030): scope_tasks/specs/wallet_asset/WAL-024_030_asset_config_spec.md
- [x] WAL-025 Implement confirmation requirement settings per asset.
  - AC: Config changes audited; enforcement verified with negative tests.
- [x] WAL-026 Implement decimal precision settings per asset.
  - AC: Config changes audited; enforcement verified with negative tests.
- [x] WAL-027 Implement trading pair eligibility settings per asset.
  - AC: Config changes audited; enforcement verified with negative tests.
- [x] WAL-028 Implement margin eligibility settings per asset.
  - AC: Config changes audited; enforcement verified with negative tests.
- [x] WAL-029 Implement staking eligibility settings per asset.
  - AC: Config changes audited; enforcement verified with negative tests.
- [x] WAL-030 Implement withdrawal network options per asset.
  - AC: Config changes audited; enforcement verified with negative tests.

## Internal Transfers
- [x] WAL-031 Implement transfers between own accounts and sub-accounts.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
  - Spec draft (WAL-031..WAL-040): scope_tasks/specs/wallet_asset/WAL-031_040_internal_transfers_spec.md
- [x] WAL-032 Implement transfers to other platform users by email/username.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-033 Implement transfers between spot and margin wallets.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-034 Implement transfers between spot and futures wallets.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-035 Implement transfers to staking/savings products.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-036 Implement instant settlement for internal transfers.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-037 Implement zero-fee policy for internal transfers.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-038 Implement transfer notes/memos.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-039 Implement scheduled transfers.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.
- [x] WAL-040 Implement recurring transfer rules.
  - AC: Transfers atomic and idempotent; ledger reconciliation and audit logs verified.

## Asset Lifecycle Management
- [x] WAL-041 Define asset listing policy, checklist, and required metadata.
  - AC: Policy and checklist documented, approved, and stored in repo.
  - Spec draft (WAL-041..WAL-050): scope_tasks/specs/wallet_asset/WAL-041_050_asset_lifecycle_spec.md
- [x] WAL-042 Implement asset listing request intake and document storage.
  - AC: Intake captures requests with audit trail and required attachments.
- [x] WAL-043 Implement multi-team review workflow (risk, compliance, tech).
  - AC: Review states support approvals with timestamps and reviewers.
- [x] WAL-044 Implement launch readiness gating and go-live checklist.
  - AC: Go-live blocked until checklist completed and approvals recorded.
- [x] WAL-045 Define delisting criteria, timeline templates, and stakeholder approvals.
  - AC: Delisting criteria and timelines approved by compliance/legal.
- [x] WAL-046 Implement delisting communications and customer notice triggers.
  - AC: Notice templates trigger on schedule with delivery logs.
- [x] WAL-047 Implement delisting execution (trading halt, order cancels, withdrawal-only).
  - AC: Orders cancelled and asset state updated per delisting plan.
- [x] WAL-048 Implement asset and network status model (deposit/withdraw/trading flags).
  - AC: Status model supports per-asset and per-network flags.
- [x] WAL-049 Implement maintenance scheduling and approval workflow for assets/networks.
  - AC: Maintenance windows require approvals and conflict checks.
- [x] WAL-050 Implement status propagation to APIs, UI, and status page.
  - AC: Status updates visible in APIs, UI, and status page within SLA.

## Ledger and Settlement
- [x] WAL-051 Define double-entry ledger schema and account taxonomy.
  - AC: Schema and chart of accounts documented and approved by finance.
  - Spec draft (WAL-051..WAL-062): scope_tasks/specs/wallet_asset/WAL-051_062_ledger_settlement_spec.md
- [x] WAL-052 Implement ledger service with posting API and validation rules.
  - AC: Posting API validates entries and has unit tests for constraints.
- [x] WAL-053 Implement idempotent posting keys and dedupe handling.
  - AC: Duplicate posts return idempotent responses with tests.
- [x] WAL-054 Implement reversal and adjustment workflows with approvals.
  - AC: Reversals create offset entries with approval logs.
- [x] WAL-055 Implement wallet balance snapshots and historical balance queries.
  - AC: Snapshots run on schedule and queries return consistent balances.
- [x] WAL-056 Implement spot trade settlement postings (base/quote legs).
  - AC: Each trade produces balanced base/quote postings with tests.
- [x] WAL-057 Implement fee postings for spot trades (maker/taker).
  - AC: Fee postings match fee engine outputs in tests.
- [x] WAL-058 Implement margin borrow interest accrual postings.
  - AC: Interest accruals post on schedule with reconciliation samples.
- [x] WAL-059 Implement derivatives funding and liquidation postings.
  - AC: Funding/liquidation postings emitted and reconciled.
- [x] WAL-060 Implement staking/yield reward postings.
  - AC: Reward postings match staking engine outputs.
- [x] WAL-061 Implement ledger export endpoints and reconciliation views.
  - AC: Exports available in CSV and recon view shows variances.
- [x] WAL-062 Implement ledger integrity checks (trial balance, invariants) with alerting.
  - AC: Trial balance runs daily and alerts on imbalance.
