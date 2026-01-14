# PAY-058 to PAY-062 Reconciliation Detail Specification

Status: Draft

## Purpose
Define ingestion of bank statements, reconciliation rules, and discrepancy workflows.

## Goals
- Automated matching with exception handling.
- Finance-friendly reporting and audit trails.

## Bank Statement Ingestion (PAY-058)
- Ingest via SFTP or API with checksum validation.
- Parse formats per bank and normalize fields.

## Fiat Matching Rules (PAY-059)
- Match on reference, amount, date, and counterparty.
- Exceptions routed to review queue.

## On-Chain Reconciliation (PAY-060)
- Match blockchain transactions to ledger entries with reorg safety.

## Reconciliation Reports (PAY-061)
- Report by rail with summaries and exceptions.

## Discrepancy Workflow (PAY-062)
- Adjustments require approvals and dual control.

## Failure Modes
- Statement parsing error: quarantine file and alert.
- Reconciliation gap: escalate to finance.

## Test Plan
- Parsing and checksum validation tests.
- Exception routing and approval tests.
