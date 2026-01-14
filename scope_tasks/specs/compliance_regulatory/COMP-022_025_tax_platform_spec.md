# COMP-022 to COMP-025 Tax Reporting Platform Specification

Status: Draft

## Purpose
Define regulatory tax reporting pipelines for US and EU and adapters by jurisdiction.

## Goals
- Conform to statutory schemas and retention requirements.
- Provide reconciliation against ledger.

## Non-Goals
- Filing on behalf of users beyond data provision.

## 1099 Pipeline (COMP-022)
- Generate 1099 reports for eligible US users.

## DAC7 or DAC8 (COMP-023)
- EU reporting pipeline aligned to DAC7 or DAC8.

## CRS Reporting (COMP-024)
- Common Reporting Standard data generation.

## Jurisdiction Adapters (COMP-025)
- Pluggable adapters for local schemas.

## Failure Modes
- Schema mismatch: fail closed and alert.

## Test Plan
- Statutory schema validation tests.
- Reconciliation checks against ledger totals.
