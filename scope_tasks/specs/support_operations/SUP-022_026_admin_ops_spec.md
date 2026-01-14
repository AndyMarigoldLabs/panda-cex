# SUP-022 to SUP-026 Admin and Ops Tooling Specification

Status: Draft

## Purpose
Define admin tooling for support, KYC, withdrawals, and account actions.

## Goals
- Secure admin access with full audit logs.
- Efficient ops workflows.

## Non-Goals
- UI design details.

## Tools
- Admin console auth and RBAC (SUP-022).
- KYC review queue and decisioning UI (SUP-023).
- Withdrawal review queue and approvals (SUP-024).
- Account freeze, reset, and notes tooling (SUP-025).
- Communication logs and audit trails (SUP-026).

## Failure Modes
- Permission mismatch: deny and log.

## Test Plan
- RBAC enforcement tests.
- Approval workflow tests.
