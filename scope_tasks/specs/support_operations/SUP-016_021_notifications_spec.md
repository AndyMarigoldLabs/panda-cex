# SUP-016 to SUP-021 Notifications and Communications Specification

Status: Draft

## Purpose
Define notification templates, delivery infrastructure, preferences, and audit logging.

## Goals
- Reliable multi-channel messaging with consent tracking.
- Compliance separation of marketing vs transactional messages.

## Non-Goals
- Marketing strategy.

## Notifications
- Templates, localization, and branding (SUP-016).
- Delivery service with providers (SUP-017).
- Preference center and consent logging (SUP-018).
- Delivery monitoring, retries, failover (SUP-019).
- Marketing vs transactional tagging (SUP-020).
- Notification audit log and export (SUP-021).

## Failure Modes
- Provider outage: failover to backup and alert.

## Test Plan
- Delivery and retry tests.
- Consent logging validation.
