# Changelog

## 0.2.0
- Added deterministic JSON-only timeline summary via `--summary` and Rust `summarize` / `summary_to_json` APIs.
- Summary counts unique events and input occurrences by source and event label, earliest/latest UTC bounds, duplicate row count, and no event details.
- Added summary regression tests, community templates, documentation, and original SVG identity.

## 0.1.0
- Initial preview CLI/library, strict CSV/JSON input schemas, normalization, exact semantic deduplication, deterministic JSON and protected CSV output.
