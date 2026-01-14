# USER-022 to USER-029 KYC and AML Components Specification

Status: Draft

## Purpose
Define core verification components for identity, address, and screening.

## Goals
- Consistent evidence capture with audit trails.
- Automated and manual review workflows.

## Non-Goals
- Provider-specific API details.

## Document Capture and OCR (USER-022)
- Capture ID images with quality checks.
- OCR extraction with validation of required fields.
- Store evidence with encrypted retention policy.

## Liveness Detection (USER-023)
- Passive or active liveness based on provider.
- Store liveness result and confidence score.

## Face Matching (USER-024)
- Compare selfie with ID photo and require minimum score.
- Handle manual review on borderline scores.

## Address Verification (USER-025)
- Accept utility bill or bank statement within time window.
- Validate name and address match account profile.

## PEP Screening (USER-026)
- Screen against PEP lists with configurable thresholds.
- Escalate matches to manual review.

## Sanctions Screening (USER-027)
- Screen against OFAC, UN, EU lists.
- Block onboarding for confirmed matches.

## Adverse Media Screening (USER-028)
- Run periodic adverse media checks.
- Maintain evidence and review decisions.

## Ongoing Monitoring (USER-029)
- Rescreen on schedule and on profile changes.
- Trigger alerts on new matches or risk changes.

## Failure Modes
- Provider errors: retry with backoff and notify user.
- OCR mismatch: require manual review.

## Test Plan
- Sample document validation and failure cases.
- Screening match and non-match scenarios.
- Monitoring cadence and re-screen events.
