# INFRA-019 to INFRA-024 Data Storage Specification

Status: Draft

## Purpose
Define data store choices, retention, and backup requirements.

## Goals
- Reliable storage with tested backups and restore.

## Non-Goals
- Schema definitions for application services.

## Storage Components
- PostgreSQL for account data (INFRA-019).
- TimescaleDB for time series (INFRA-020).
- Redis cluster for caching and sessions (INFRA-021).
- Kafka topics and retention (INFRA-022).
- ClickHouse for analytics (INFRA-023).
- Object storage for archives (INFRA-024).

## Failure Modes
- Storage outage: failover to replicas.

## Test Plan
- Backup and restore tests.
- Retention policy validation.
