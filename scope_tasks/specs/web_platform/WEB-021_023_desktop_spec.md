# WEB-021 to WEB-023 Desktop Application Specification

Status: Draft

## Purpose
Define desktop application shell, updates, and security hardening.

## Goals
- Reliable desktop builds with secure defaults.

## Non-Goals
- Desktop installer branding.

## Features
- Electron shell for desktop app (WEB-021).
- Auto-update pipeline (WEB-022).
- Security hardening with sandboxing, CSP, and code signing (WEB-023).

## Failure Modes
- Update failure: rollback to previous version.

## Test Plan
- Auto-update integration tests.
- Code signing verification tests.
