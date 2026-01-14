# PAY-009 to PAY-013 Card Deposit Payments Specification

Status: Draft

## Purpose
Define card deposit flows including 3DS and fraud scoring.

## Goals
- High approval rates with strong fraud controls.
- Correct ledger postings for auth, capture, and settlement.
- Complete audit logging and dispute readiness.

## Non-Goals
- Card processor selection or pricing.

## Flow
1. Client submits card payment intent.
2. Tokenize card and run fraud scoring.
3. If required, run 3DS challenge or frictionless flow.
4. Authorize and capture payment.
5. Post deposit to ledger after capture confirmation.

## 3D Secure (PAY-012)
- Support challenge and frictionless flows.
- Handle step-up on risk or issuer requirements.

## Fraud Scoring (PAY-013)
- Risk engine returns allow, review, or deny.
- Manual review queue for borderline cases.

## Failure Modes
- Soft or hard declines and retries handled without duplicate posting.
- 3DS failures revert authorization and log reasons.
- Fraud engine outage falls back to conservative policy.

## Test Plan
- Auth, capture, decline, and reversal tests in sandbox.
- 3DS challenge and timeout tests.
- Fraud score threshold tuning with audit logs.
