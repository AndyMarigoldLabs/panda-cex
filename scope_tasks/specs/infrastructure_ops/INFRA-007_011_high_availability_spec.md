# INFRA-007 to INFRA-011 High Availability Specification

Status: Draft

## Purpose
Define HA topology, active-active services, and failover procedures.

## Goals
- Meet RTO and RPO targets with documented drills.

## Non-Goals
- Vendor selection for hosting.

## Multi-Region Topology (INFRA-007)
- Primary and secondary regions with traffic steering.

## Active-Active (INFRA-008)
- Stateless services run active-active where possible.

## Database Replication (INFRA-009)
- Cross-region replication with failover.

## Scaling and Health Checks (INFRA-010)
- Auto scaling with readiness and liveness probes.

## Failover Runbooks (INFRA-011)
- Automated runbooks and drill validation.

## Failure Modes
- Split-brain: enforce leader election and fencing.

## Test Plan
- Regular failover drills.
- Replication lag monitoring tests.
