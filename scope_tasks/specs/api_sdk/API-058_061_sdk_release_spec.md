# API-058 to API-061 SDK Release and Quality Specification

Status: Draft

## Purpose
Define SDK packaging, release automation, and compatibility policy.

## Goals
- Reproducible builds and releases.
- Clear compatibility and deprecation timelines.

## Non-Goals
- Marketing release notes.

## Packaging Pipelines (API-058)
- PyPI, npm, crates.io, Maven, NuGet.

## Release Automation (API-059)
- Semver tagging and changelog generation.

## Integration Tests (API-060)
- Run against staging and block on failures.

## Compatibility Matrix (API-061)
- Published matrix with deprecation policy.

## Failure Modes
- Release pipeline failure: rollback and notify.

## Test Plan
- Smoke install tests.
- Release workflow validation.
