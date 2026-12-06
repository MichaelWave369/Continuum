# First Experience — R0.1 experimental protocol

## Goal
Demonstrate that a finite, explicit representation of an experience survives process shutdown and can be independently checked after reopening, without inferring sensory completeness, truth, consciousness, or renewed authority.

## Event contract
Records have canonical UTF-8 encoding with length-prefixing of each field and a fixed maximum of 4096 bytes per field. Each experience includes an operator-assigned observer ID, source ID, logical tick, one of three evidence kinds (OBSERVATION, SELF_REPORT, INFERENCE), text, purpose, and explicit consent bit. Records cannot be silently confused across evidence kinds. An empty field, oversized field, zero tick, invalid purpose or nonmonotonic time fails closed.

Evidence is sorted only by the operator's submitted order, which is preserved. Duplicate observer/source/tick/kind events are rejected, as is repeated event content. Conflicting claims remain separately representable and are **not** consolidated into ground truth.

## Ledger
Each accepted event is chained to its predecessor with SHA-256 using a domain-separated byte encoding and length-prefixed fields. The store serializes the exact event encoding plus per-record digest, and ends with an independently checked final commitment. Strict UTF-8 decoding and canonical re-encoding reject malformed, trailing or truncated material. Input bounds guard unbounded allocation. A digest authenticates nothing by itself: readers must obtain the expected root from a separately trusted channel before treating the result as tamper evidence against an adversary who can rewrite the whole file.

## Consent and authority
All entries require an explicit recorded opt-in for their declared purpose. A denial is rejected before writing. Consent is local fixture metadata, not a legally or operationally verified grant. On import, all consent is historical only; consumers must obtain fresh authorization separately for any use or transfer. No API can execute actions.

## Acceptance matrix
- Valid synthetic input round-trips, including separate OS process CLI calls
- Byte-identical canonical serialization and stable root across repeated runs
- Mutation of any field or digest rejected
- Truncation, unsupported version, extra trailing bytes, invalid UTF-8 refused
- Duplicate events and nonmonotonic ticks refused
- Missing consent, empty/oversized fields, unknown evidence kind refused
- Explicitly differentiate observation, self-report, inference
- Never infer continuity of consciousness or physical/biological facts

## Integration hold
No direct writes to PhiMemory9, Memoria, PhiOS, Vibe, PHB, or any external data store. No sensor ingestion or personal information. An independently reviewed adapter contract is required before any cross-repository integration.
