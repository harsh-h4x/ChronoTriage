# Frequently Asked Questions

## What does ChronoTriage do?

ChronoTriage normalises, merges and reports incident timelines from authorised CSV and JSON exports. It is a Rust library and CLI that works fully offline.

## Does it send my data anywhere?

No. ChronoTriage is offline by design. Your exports stay on your machine, which makes it suitable for sensitive incident material.

## Which input formats are supported?

CSV and JSON exports that match the schemas in the schemas folder. See the examples folder for sample inputs and expected outputs.

## How are time zones handled?

Timestamps are normalised to a common timeline so events from different sources can be merged in order. Check the README for the exact rules and how ambiguous timestamps are reported.

## Can I use it as a library?

Yes. The core logic is a Rust library, and the CLI is a thin wrapper over it. See the README for crate usage.

## How do I report a problem?

Open an issue with a small, synthetic input that reproduces the problem. Never attach real incident exports or personal data.
