# PAY-030 to PAY-036 Fiat Withdrawals Specification

Status: Draft

## Purpose
Define fiat withdrawal flows across ACH, wires, SEPA, Faster Payments, card payouts, PayPal, and check by mail.

## Goals
- Secure withdrawal approvals and audit trails.
- Accurate ledger debits with reversal handling.

## Non-Goals
- Bank payout partner selection.

## Common Flow
1. User submits withdrawal request.
2. Validate limits, KYC, and risk checks.
3. Place funds on hold and queue payout.
4. Send payout instruction to provider.
5. Update ledger on completion or failure.

## Rail Notes
- ACH (PAY-030): support returns and R codes.
- Wire (PAY-031): track beneficiary details and OFAC checks.
- SEPA (PAY-032) and Faster Payments (PAY-033): near real-time confirmation.
- Card payouts (PAY-034): Visa Direct or Mastercard Send.
- PayPal (PAY-035): API payout and webhooks.
- Check by mail (PAY-036): address validation and tracking.

## Failure Modes
- Return or reversal triggers ledger rollback and notification.
- Provider outage queues withdrawals with status pending.

## Test Plan
- Sandbox payout tests with success and failure.
- Return and reversal handling.
