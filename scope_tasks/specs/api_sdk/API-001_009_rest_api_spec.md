# API-001 to API-009 REST API Specification

Status: Draft

## Purpose
Define REST API standards, authentication, validation, and core endpoint categories.

## Goals
- Consistent resource naming and error contracts.
- Secure signing and replay protection.
- Tiered rate limiting and IP allowlists.

## Non-Goals
- Full endpoint catalog.

## Standards (API-001)
- Resource naming, versioning, pagination, and error schema.

## JSON Schemas (API-002)
- Request and response validation with strict types.

## Rate Limits (API-003)
- Tiered limits by plan and API key.

## HMAC Signing (API-004)
- HMAC-SHA256 signature with canonical payload.

## Timestamp Validation (API-005)
- Reject requests outside time window; enforce nonce.

## IP Whitelisting (API-006)
- Allowlist for sensitive endpoints.

## Public Endpoints (API-007)
- Market data and system status.

## Private Endpoints (API-008)
- Account, trading, wallet operations.

## Authenticated Order Management (API-009)
- Order placement, cancel, and amend with idempotency.

## Failure Modes
- Signature mismatch: reject with auth error.
- Rate limit exceeded: return standard error with retry info.

## Test Plan
- Signing and replay protection tests.
- Schema validation tests.
- Rate limit boundary tests.
