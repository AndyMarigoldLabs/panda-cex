# SEC-001 to SEC-007 Secure Development Specification

Status: Draft

## Purpose
Define secure development practices and CI security scanning requirements.

## Goals
- Security-by-design practices embedded in delivery.
- Automated scanning with release gates.

## Non-Goals
- Vendor selection for security tools.

## Design Review Checklist (SEC-001)
- Security checklist required for new services and major changes.

## Threat Modeling (SEC-002)
- Use standardized templates with signoff.

## Code Review Rules (SEC-003)
- Mandatory reviewers for security-critical changes.

## Scanning
- SAST in CI (SEC-004).
- DAST in staging (SEC-005).
- Dependency scanning in CI (SEC-006).
- Container image scanning (SEC-007).

## Failure Modes
- High severity findings block release until resolved.

## Test Plan
- CI enforcement tests for all scanners.
- Checklist and threat model evidence reviews.
