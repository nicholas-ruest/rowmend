# ADR 0018: Prove reversibility before export

Status: accepted (2026-12-29)

## Context
Cutovers get rolled back.

## Alternatives considered
Keep originals only; diff report; executable inverse patch.

## Decision
Each reverse patch is applied in memory and must reproduce the mapped source table or export fails. The mapped table is what was compared: ignored columns, original column names, row order and number spelling in typed sources are not recovered, so keep the original files.

## Tradeoffs
Patch is in Rowmend's JSON form, not a database script.

## Consequences
Rollback data is checked, not assumed.

## Validation
rm-patch inverse_restores_each_source_exactly; rm-app.
