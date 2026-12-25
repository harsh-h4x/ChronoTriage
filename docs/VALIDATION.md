# v0.3.0 release validation

Local Linux x86_64, Rust 1.101.0, synthetic data only.

- `cargo test --locked --all-targets`: 22 tests passed (4 CLI, 8 timeline, 10 window/quality). Runnable examples compiled.
- `cargo run --locked --example window_quality`: selected 3 occurrences and 2 unique events; expected duplicate/alias/simultaneous values.
- `python scripts/validate_schemas.py target/release/chronotriage`: six successful Draft 2020-12 structure validations across three JSON reports and populated/empty windows (Python jsonschema 4.26.0).
- `cargo run --release --locked --example bench_synthetic`: generated 11,000 rows, 10,000 unique, window 3,600 unique and 3,960 occurrences. One local run measured 12.165 ms merge and 5.265 ms filter+quality. Timing is machine/load dependent, not a general throughput guarantee.
- README image is a rendered transcript of an actual local fixture execution; not a product dashboard or live incident.

CI, package downloads and platform checks are separately visible on their own GitHub pages. Validation does not establish evidentiary authenticity, full log coverage, correctness for unknown source clocks, or general production suitability.
