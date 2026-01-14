# INFRA-025 to INFRA-028 Security Infrastructure Specification

Status: Draft

## Purpose
Define edge and network security controls.

## Goals
- Protect against DDoS and network attacks.
- Detect and alert on intrusions.

## Non-Goals
- Application level security controls.

## Controls
- DDoS protection and edge shielding (INFRA-025).
- WAF policies (INFRA-026).
- VPC isolation and segmentation (INFRA-027).
- Intrusion detection and alerting (INFRA-028).

## Failure Modes
- WAF misconfiguration: fail open only for low risk endpoints.

## Test Plan
- Security control validation tests.
- Alerting pipeline tests.
