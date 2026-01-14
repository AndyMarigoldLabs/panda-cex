# FEE-023 to FEE-028 Fee Settlement and Reporting Specification

Status: Draft

## Purpose
Define fee posting, reconciliation, subscription invoicing, and reporting.

## Goals
- Accurate fee postings with idempotency.
- Finance-ready reporting and exports.

## Non-Goals
- Full accounting system integration.

## Fee Posting Rules (FEE-023)
- Mapping for spot, futures, funding, liquidation fees.

## Fee Posting Pipeline (FEE-024)
- Idempotent postings with retries and backoff.

## Reconciliation Reports (FEE-025)
- Daily variance alerts and thresholds.

## Subscription Invoices (FEE-026)
- Generate invoices and store receipts.

## Proration and Credits (FEE-027)
- Handle upgrades, downgrades, refunds.

## Revenue Exports (FEE-028)
- Scheduled exports for finance.

## Failure Modes
- Posting failure: queue and retry.

## Test Plan
- Reconciliation and variance tests.
- Invoice generation tests.
