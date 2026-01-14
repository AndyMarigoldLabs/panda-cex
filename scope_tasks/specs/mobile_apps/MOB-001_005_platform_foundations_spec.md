# MOB-001 to MOB-005 Mobile Platform Foundations Specification

Status: Draft

## Purpose
Define mobile architecture, native apps, shared modules, and notifications.

## Goals
- Consistent architecture across iOS and Android.
- Reliable push notifications.

## Non-Goals
- UI design system details.

## Foundations
- Mobile architecture and shared components (MOB-001).
- iOS app in Swift or SwiftUI (MOB-002).
- Android app in Kotlin or Compose (MOB-003).
- React Native shared modules if used (MOB-004).
- Push notification integration (MOB-005).

## Failure Modes
- Push delivery failure: fallback to email where applicable.

## Test Plan
- Architecture review signoff.
- Push notification integration tests.
