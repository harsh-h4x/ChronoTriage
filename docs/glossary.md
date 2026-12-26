# Glossary

This glossary explains time and timestamp terms used when triaging records with ChronoTriage.

## Terms

**Daylight saving time**
A seasonal clock change in some regions. It can create repeated or skipped local times, so a local timestamp may be ambiguous without an offset.

**Duration**
The length of time between two instants. A duration is different from a date or a time of day.

**Epoch**
A reference instant from which a numeric timestamp is counted. Unix time counts seconds since 1970-01-01 00:00:00 UTC, excluding leap seconds in the usual representation.

**Instant**
A specific point in time, independent of how it is formatted for display.

**ISO 8601**
An international format for dates and times, for example `2026-12-27T03:28:00Z`. The trailing `Z` indicates UTC.

**Leap second**
An occasional extra second used to keep civil time close to Earth rotation. Many systems handle leap seconds by repeating or smearing time.

**Local time**
Time shown for a place or user, based on a time zone and its rules for that date.

**Monotonic clock**
A clock used for measuring elapsed time that should not jump backwards when the wall clock is adjusted.

**Offset**
The difference between local time and UTC at a given instant, such as `+05:00`. An offset alone does not identify a time zone.

**Time zone**
A named set of rules for local time in a region, such as `Asia/Karachi`. Rules can change over history.

**Timestamp**
A value that identifies when something happened. Always check its unit, epoch and time zone before comparing it with other values.

**UTC**
Coordinated Universal Time, the common reference for timestamps across regions.

**Wall clock**
The civil date and time shown to users. It can move when clocks are synchronised or daylight saving rules apply.

## Triage notes

Record the original timestamp text, the assumed unit, the epoch and the time zone used for interpretation. Preserve those details when reporting a suspected ordering problem.
