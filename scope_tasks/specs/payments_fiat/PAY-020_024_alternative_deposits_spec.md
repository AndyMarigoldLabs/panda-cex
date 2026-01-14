# PAY-020 to PAY-024 Alternative Deposit Methods Specification

Status: Draft

## Purpose
Define alternative funding mechanisms: bank linking, open banking, prepaid, gift cards, and P2P marketplace deposits.

## Goals
- Secure account verification and consent flows.
- Consistent limits and fraud controls.

## Non-Goals
- Marketplace matching engine beyond deposits.

## Bank Linking (PAY-020)
- Use Plaid, MX, or Yodlee for account verification.
- Store tokens encrypted and rotate access.

## Open Banking (PAY-021)
- PSD2 payment initiation with consent, SCA, and status tracking.

## Prepaid Cards (PAY-022)
- Restrict by issuer and apply velocity limits.

## Gift Cards (PAY-023)
- Validate card source, apply KYC gating and restrictions.

## P2P Marketplace (PAY-024)
- Escrow funds until both sides confirm.
- Dispute handling with manual review.

## Failure Modes
- Consent revoked: disable funding method.
- Provider outage: block new deposits and queue retries.

## Test Plan
- Provider sandbox tests and error flows.
- Escrow, dispute, and chargeback scenarios.
