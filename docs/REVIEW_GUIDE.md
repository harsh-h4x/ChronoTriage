# Offline time-window and report-quality review

ChronoTriage organizes exports you already have permission to review. It does not collect live events, investigate systems, identify attackers, authenticate evidence or determine whether records are missing.

## Time windows

```sh
chronotriage --from 2026-12-25T00:00:00.500Z --until 2026-12-25T00:00:03.250Z --quality examples/quality.csv
```

- `--from` is inclusive, `--until` is exclusive: adjacent windows do not overlap.
- Either bound may be omitted. Explicit known offsets are required; both bounds are converted to UTC. Equal/reversed windows fail. UTC years outside 0000–9999 are rejected because the output schema uses fixed four-digit UTC years.
- Bounds apply to the merged timeline. An exact duplicate group is retained or excluded together; event occurrences and unique counts are recomputed for the selected subset.
- No records in the window is a successful empty output, not evidence that nothing happened.
- The same window can be used with normal timeline JSON, CSV, summary or quality report mode.

## Quality observations

```sh
chronotriage --quality examples/quality.csv
```

| Field | Meaning |
|---|---|
| `duplicate_groups` | Number of unique groups with more than one input occurrence. Not the total duplicate rows. |
| `timestamp_alias_groups` | Groups with multiple distinct original timestamp strings but the same normalized event. |
| `simultaneous_instant_groups` | Distinct instants at which two or more different normalized events occur; not inherently suspicious. |
| `distinct_instants` | Number of distinct normalized timestamps. |
| `largest_observed_gap_seconds_floor` | Largest interval between adjacent distinct observed instants, floored to whole seconds; null with fewer than two distinct instants. |
| `by_source` | Observed earliest/latest UTC bounds and counts for each source label. |

A largest observed gap is not a measure of lost telemetry, source uptime, or event coverage. Out-of-window observations are deliberately excluded. Multiple identical rows are not evidence of independent corroboration. Review source semantics and original data separately.

Quality mode is JSON-only and cannot be combined with `--summary`. Event detail text is omitted, but timing and source labels may still be sensitive. The typed library APIs `TimeWindow`, `filter_timeline`, `quality_report`, and `quality_to_json` provide the same behavior. Quality/filter operations validate consistency of normalized timeline metadata before use; this is not evidence authentication.

## Machine-readable contracts

The [timeline](../schemas/timeline.schema.json), [summary](../schemas/summary.schema.json) and [quality](../schemas/quality.schema.json) JSON Schema files describe the version-1 output structures. They validate form and fields, not cross-field consistency, date semantics, provenance, or semantic correctness.

Use the supplied synthetic-only example with `cargo run --locked --example window_quality`. See the main README for limits and input contracts.
