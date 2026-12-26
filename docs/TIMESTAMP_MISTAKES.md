# Common timestamp mistakes

ChronoTriage accepts RFC 3339 timestamps with a known offset or UTC. The examples below are synthetic. Fix the export at its source where you can, rather than editing timestamps by hand.

| Mistake | Synthetic example | Why it fails | Fix |
| --- | --- | --- | --- |
| No offset | `2026-12-25T02:31:00` | The local time cannot be placed on a UTC timeline. | Add the source offset, for example `2026-12-25T02:31:00+05:00`, or export in UTC with `Z`. |
| Unknown offset | `2026-12-25T02:31:00-00:00` | RFC 3339 uses `-00:00` when the local offset is unknown, and ChronoTriage rejects it. | Use the real offset, or `Z` if the time is already UTC. |
| Space instead of `T` | `2026-12-25 02:31:00Z` | It is not the accepted RFC 3339 form. | Use `2026-12-25T02:31:00Z`. |
| Leap second | `2026-12-25T23:59:60Z` | Leap seconds are rejected. | Check how the source system records the leap second and export a supported representation. Do not silently move the event to another second. |
| Date only | `2026-12-25` | There is no time of day or offset to normalise. | Export the full timestamp from the source. |

## What to check first

1. Confirm the source clock and time zone before you merge exports. ChronoTriage converts offsets to UTC, but it does not correct a misconfigured clock.
2. Keep the original export unchanged. The merged output preserves the original timestamp strings, so you can trace each UTC value back to its source.
3. If one row is rejected, fix that row in the export and run the whole merge again. Malformed input returns code 2 and does not produce a partial success output.

See [timestamp and duplicate semantics](TIMESTAMP_SEMANTICS.md) for the full rules.
