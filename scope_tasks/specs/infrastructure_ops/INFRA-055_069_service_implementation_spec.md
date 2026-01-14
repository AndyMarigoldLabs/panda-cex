# INFRA-055 to INFRA-069 Service Implementation Specification

Status: Draft

## Purpose
Define contracts, schemas, and eventing for core services.

## Goals
- Clear API contracts and outbox patterns.
- Consistent schema migrations and event publishing.

## Non-Goals
- Full service code implementation.

## Account Service (INFRA-055 to INFRA-057)
- API contract, schema migrations, and outbox events.

## Wallet Service (INFRA-058 to INFRA-060)
- API contract, schema migrations, and outbox events.

## Trading Service (INFRA-061 to INFRA-063)
- API contract, schema migrations, and outbox events.

## Market Data Service (INFRA-064 to INFRA-066)
- Storage model and ingest pipeline from Kafka.

## Risk Service (INFRA-067 to INFRA-069)
- Rules model, config storage, and alerting.

## Failure Modes
- Outbox failure: retry and alert.

## Test Plan
- Migration rollback tests.
- Outbox idempotency tests.
