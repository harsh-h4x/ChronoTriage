<p align="center"><img src="assets/banner.svg" alt="ChronoTriage: Normalize, Merge, Review" width="860"></p>

# ChronoTriage

[![CI](https://github.com/harsh-h4x/ChronoTriage/actions/workflows/ci.yml/badge.svg)](https://github.com/harsh-h4x/ChronoTriage/actions/workflows/ci.yml) [![GitHub release](https://img.shields.io/github/v/release/harsh-h4x/ChronoTriage?include_prereleases)](https://github.com/harsh-h4x/ChronoTriage/releases) [![License: MIT](https://img.shields.io/badge/License-MIT-70e4ca.svg)](LICENSE)

[Releases](https://github.com/harsh-h4x/ChronoTriage/releases) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)

**Make timelines from incident exports, without touching production systems.** A Rust library and CLI for converting explicitly supplied CSV/JSON events into a deterministic review timeline. Intended for authorized incident responders, IT operations, auditors, and classroom labs.

## What it does

- Normalize RFC 3339 timestamps (including explicit time-zone offsets) to UTC nanoseconds.
- Merge multiple event exports; sort by UTC instant and then source/event/detail.
- Merge exact semantic duplicates, retaining original timestamp representations and occurrence counts. Counts do not imply independent corroboration.
- Select a half-open timestamp window with inclusive start and exclusive end.
- Inspect structural quality observations including duplicate groups, timestamp aliases, simultaneous distinct events, gaps, and source bounds.
- Generate compact JSON summary counts by source and event kind, UTC bounds, and duplicate occurrences without event detail.
- Output canonical JSON or a spreadsheet-neutralized CSV view. Never overwrites output files.
- Operate offline, without collection agents, credential access, shell commands, network scans, or external services. Inputs are read-only.

## Install

Requires stable Rust (tested on Rust 1.101.0); minimum supported Rust version is not yet established. From this repository:

```sh
cargo install --git https://github.com/harsh-h4x/ChronoTriage --tag v0.3.0 --locked
```

Or build from the checked-out source with `cargo build --release --locked`. Check the actual GitHub release assets for availability; no crates.io publication is implied.

## Try the synthetic example

```sh
cargo run --locked -- examples/operations.csv examples/monitor.json
cargo run --locked -- --format csv --output report.csv examples/operations.csv examples/monitor.json
```

The sample has four rows, three unique events, one duplicate present in both inputs (different timestamp representations). UTC sorting puts the maintenance-start first.

## Summary for safer operational review

```sh
cargo run --locked -- --summary examples/operations.csv examples/monitor.json
```

Summary mode reports input occurrences, unique events, duplicate occurrences, earliest/latest normalized UTC timestamp and ordered counts by source/event kind. It deliberately omits event detail text; source names, event labels and times may remain sensitive, so review before sharing. JSON-only; `--format csv --summary` is rejected.

The public library also provides `summarize(&timeline)` and `summary_to_json(&summary)`. Counts of duplicates reflect aggregation, not independent evidence.

## Time-window and quality review

```sh
cargo run --locked -- --quality --from 2026-12-25T00:00:00.500Z \
  --until 2026-12-25T00:00:03.250Z examples/quality.csv
```

![Rendered terminal output of the actual synthetic quality run](assets/quality-demo.png)

The selected window preserves three input occurrences as two unique events. Structural quality values describe supplied records only; they do not establish missing logs, independent corroboration, or anomalous behavior. Mode is JSON-only. See [quality review guide](docs/REVIEW_GUIDE.md) and [JSON schemas](schemas/).

## Captured synthetic workflow

![ChronoTriage captured command output rendered as a silent terminal replay](assets/synthetic-workflow.gif)

[Static screenshot, exact commands, captured transcript and limitations](docs/synthetic-workflow.md). The animation replays captured CLI output from a local Linux x86_64 run using bundled fictional inputs; it is not a native GUI recording.

## Input contract

CSV requires exactly these four headers, each once, in any order:

```csv
timestamp,source,event,detail
2026-12-25T08:01:00+05:30,service-a,maintenance-start,Synthetic change window
```

JSON is an array of objects with exactly the same four string fields:

```json
[
  {"timestamp":"2026-12-25T02:31:00Z","source":"service-a","event":"maintenance-start","detail":"Synthetic change window"}
]
```

Specify known offsets or UTC; naive time zones, unknown offset `-00:00` and leap seconds are rejected. UTC year overflow outside 0000–9999 is rejected. Source and event must be nonblank; detail may be empty. No NUL characters. Source, event and detail are limited to 4 KiB per field. Input limits: 64 files, 16 MiB each, 64 MiB aggregate, 100,000 rows. CLI takes regular local files (symlinks rejected). Malformed data returns code 2; successful writes return 0. No partial success on malformed input. An I/O failure during output may leave a partial file; use a new output path on retry.

The canonical JSON schema contains version, input/unique counts and records with UTC timestamp, source/event/detail, original timestamp strings and occurrences. CSV adds a leading apostrophe to potentially spreadsheet-active text cells. JSON preserves original field text and timestamp representations, but duplicate aggregation and sorting mean it is not a byte-exact copy of the input. Preserve input exports separately.

## Library API for other Rust projects

In your Cargo.toml:

```toml
[dependencies]
chronotriage = { git = "https://github.com/harsh-h4x/ChronoTriage", tag = "v0.3.0" }
```

```rust
use chronotriage::{parse_events, merge_events, to_json, Format};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sample = br#"[{"timestamp":"2026-12-25T02:31:00Z","source":"demo","event":"status","detail":"synthetic"}]"#;
    let timeline = merge_events(parse_events(sample, Format::Json)?)?;
    println!("{}", String::from_utf8(to_json(&timeline)?)?);
    Ok(())
}
```

The library is free from network/file-system operations. Applications can call `to_csv` or `to_json`, construct `Event`, and consume typed `Timeline` records. Callers are responsible for their input permissions and appropriate storage.

## Boundaries

This is an organizer, not an incident detector, clock-skew estimator, data acquisition tool, evidence authentication mechanism, attribution engine, or legal chain-of-custody solution. UTC conversion does not correct misconfigured clocks. Equal rows can come from independent actions; merging is a presentation decision, so preserve originals. Hash and retain original source files separately using your evidence handling process. Outputs may contain sensitive source values; handle them like the inputs.

## Verification and development

```sh
cargo test --locked
cargo build --release --locked
cargo package --locked --allow-dirty
```

The [reproducible synthetic benchmark](examples/bench_synthetic.rs) checks 11,000 input occurrences and 10,000 unique events; run `cargo run --release --locked --example bench_synthetic` and interpret local timings only.

Optional output schema validation: `python scripts/validate_schemas.py target/release/chronotriage` (requires Python jsonschema).

The automated suite covers offset deduplication, deterministic ordering, strict schema/bounds, invalid timestamps, CSV formula neutralization, CLI output creation and no-overwrite behavior.

See [local validation results](docs/VALIDATION.md) and [Cargo registry publishing status](docs/PUBLISHING.md).

Contributions welcome: tests using synthetic inputs, docs, platform compatibility, accessibility, report interoperability.

MIT license. Version 0.3.0 preview; independently unvalidated, no production or evidentiary guarantees.
