# USER-041 to USER-050 Account Management Specification

Status: Draft

## Purpose
Define account types, sub-accounts, permissions, wallet models, and account exports.

## Goals
- Flexible account structures with strong access control.
- Clear audit trails for sensitive actions.

## Non-Goals
- Ledger accounting implementation.

## Account Types (USER-041)
- Individual, joint, corporate, institutional.
- Tier and feature flags per type.

## Sub-Accounts (USER-042)
- Parent account owns sub-accounts with scoped permissions.
- Consolidated reporting with separate balances.

## Managed Accounts (USER-043)
- Delegated permissions to managers.
- Dual approval for sensitive actions.

## Multi-Fiat Support (USER-044)
- Maintain balances per fiat currency.
- FX conversion via payment service.

## Multi-Wallet per Asset (USER-045)
- Separate wallet buckets per asset for segregation.
- Permissions enforced on wallet transfers.

## API Key Management (USER-046)
- Scoped permissions, IP restrictions, and expiry.
- Key rotation with overlap and audit log.

## IP Whitelisting (USER-047)
- Enforce IP allowlists for API and optionally for login.
- Support CIDR ranges and time-bound overrides.

## Withdrawal Address Whitelisting (USER-048)
- Allowlist per asset and network.
- Cooling period for new addresses.

## Activity Logs and Admin Review (USER-049)
- Immutable audit log with search and export.
- Admin review tools with role-based access.

## Account Data Export (USER-050)
- Export balances, trades, and account actions.
- Provide CSV and PDF with signed download links.

## Failure Modes
- Permission conflict: deny with explicit error.
- Export job failure: retry and notify user.

## Test Plan
- Permission matrix tests for account types.
- API key creation, rotation, and revoke tests.
- Address whitelist cooling period tests.
