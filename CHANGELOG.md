# Changelog

## 0.3.0
- Half-open UTC time windows for timeline, summary, and quality outputs with subset-specific counts.
- Added quality report and public APIs for duplicate/alias/simultaneous groups, observed time gaps, and per-source bounds.
- Reject invalid timelines and out-of-range normalized UTC years; ambiguous duplicate CLI options fail.
- Added synthetic window fixture, runnable Rust review and benchmark examples, structural JSON schemas, review guide, schema validation harness and actual-run terminal demo.

## 0.2.0
- Added deterministic JSON-only timeline summary via `--summary` and Rust `summarize` / `summary_to_json` APIs.
- Summary counts unique events and input occurrences by source and event label, earliest/latest UTC bounds, duplicate row count, and no event details.
- Added summary regression tests, community templates, documentation, and original SVG identity.

## 0.1.0
- Initial preview CLI/library, strict CSV/JSON input schemas, normalization, exact semantic deduplication, deterministic JSON and protected CSV output.
