//! Offline incident timeline transformation; no collection, networking or source mutation.
use chrono::{DateTime, Datelike, SecondsFormat, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_TOTAL_INPUT_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_EVENTS: usize = 100_000;
pub const MAX_FIELD_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Json,
    Csv,
}

/// Input schema shared by JSON objects and CSV records.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub timestamp: String,
    pub source: String,
    pub event: String,
    pub detail: String,
}

/// One unique event, with original timestamp representations and occurrence count.
/// The count records duplicates in input; it is not independent corroboration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimelineEvent {
    pub timestamp_utc: String,
    pub source: String,
    pub event: String,
    pub detail: String,
    pub original_timestamps: Vec<String>,
    pub occurrences: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Timeline {
    pub schema_version: u32,
    pub input_events: usize,
    pub unique_events: usize,
    pub events: Vec<TimelineEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}

/// Parse a bounded, explicitly supplied JSON array or CSV with exactly the four required headers.
/// Values are never logged on error.
pub fn parse_events(input: &[u8], format: Format) -> Result<Vec<Event>, Error> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(Error("input exceeds 16 MiB".into()));
    }
    let events = match format {
        Format::Json => serde_json::from_slice::<Vec<Event>>(input).map_err(|e| {
            Error(format!(
                "invalid JSON event array at line {}, column {}",
                e.line(),
                e.column()
            ))
        })?,
        Format::Csv => {
            let mut reader = csv::ReaderBuilder::new().from_reader(input);
            let headers = reader
                .headers()
                .map_err(|_| Error("invalid CSV header".into()))?;
            let expected = ["timestamp", "source", "event", "detail"];
            if headers.len() != expected.len()
                || expected
                    .iter()
                    .any(|&h| headers.iter().filter(|&v| v == h).count() != 1)
            {
                return Err(Error(
                    "CSV requires timestamp,source,event,detail headers exactly once".into(),
                ));
            }
            let mut events = Vec::new();
            for (index, record) in reader.deserialize::<Event>().enumerate() {
                if index >= MAX_EVENTS {
                    return Err(Error("event limit exceeded".into()));
                }
                events.push(
                    record.map_err(|_| Error(format!("invalid CSV data record {}", index + 1)))?,
                );
            }
            events
        }
    };
    if events.len() > MAX_EVENTS {
        return Err(Error("event limit exceeded".into()));
    }
    for (i, event) in events.iter().enumerate() {
        validate_event(event, i + 1)?;
    }
    Ok(events)
}

fn parse_timestamp(value: &str) -> Option<DateTime<Utc>> {
    let dt = DateTime::parse_from_rfc3339(value).ok()?;
    if dt.nanosecond() >= 1_000_000_000 || value.ends_with("-00:00") {
        return None;
    }
    let utc = dt.with_timezone(&Utc);
    (0..=9999).contains(&utc.year()).then_some(utc)
}
fn validate_event(e: &Event, index: usize) -> Result<(), Error> {
    if e.timestamp.len() > 64 || parse_timestamp(&e.timestamp).is_none() {
        return Err(Error(format!("event {index}: timestamp must be RFC3339 with a known offset; leap seconds and UTC years outside 0000–9999 unsupported")));
    }
    for (name, value, required) in [
        ("source", &e.source, true),
        ("event", &e.event, true),
        ("detail", &e.detail, false),
    ] {
        if value.len() > MAX_FIELD_BYTES
            || (required && value.trim().is_empty())
            || value.contains('\0')
        {
            return Err(Error(format!("event {index}: invalid {name} field")));
        }
    }
    Ok(())
}

/// Sort by actual UTC time, then source/event/detail (lexical); merge only exact semantic
/// duplicates with the same normalized instant. Original timestamp forms are preserved.
pub fn merge_events(events: impl IntoIterator<Item = Event>) -> Result<Timeline, Error> {
    type Key = (DateTime<Utc>, String, String, String);
    let mut unique: BTreeMap<Key, (u32, BTreeSet<String>)> = BTreeMap::new();
    let mut count = 0usize;
    let mut total_bytes = 0usize;
    for e in events {
        count += 1;
        if count > MAX_EVENTS {
            return Err(Error("event limit exceeded".into()));
        }
        validate_event(&e, count)?;
        total_bytes = total_bytes
            .saturating_add(e.timestamp.len() + e.source.len() + e.event.len() + e.detail.len());
        if total_bytes > MAX_TOTAL_INPUT_BYTES {
            return Err(Error("total event data exceeds 64 MiB".into()));
        }
        let timestamp =
            parse_timestamp(&e.timestamp).ok_or_else(|| Error("invalid timestamp".into()))?;
        let (occurrences, originals) = unique
            .entry((timestamp, e.source, e.event, e.detail))
            .or_default();
        *occurrences += 1;
        originals.insert(e.timestamp);
    }
    let events: Vec<_> = unique
        .into_iter()
        .map(
            |((instant, source, event, detail), (occurrences, originals))| TimelineEvent {
                timestamp_utc: instant.to_rfc3339_opts(SecondsFormat::Nanos, true),
                source,
                event,
                detail,
                original_timestamps: originals.into_iter().collect(),
                occurrences,
            },
        )
        .collect();
    Ok(Timeline {
        schema_version: 1,
        input_events: count,
        unique_events: events.len(),
        events,
    })
}

/// Produce the canonical JSON representation. No user-defined values are altered.
pub fn to_json(timeline: &Timeline) -> Result<Vec<u8>, Error> {
    let mut v = serde_json::to_vec_pretty(timeline)
        .map_err(|_| Error("could not serialize timeline".into()))?;
    v.push(b'\n');
    Ok(v)
}

// Spreadsheet protection: neutralize potentially interpreted leading formula markers.
// JSON retains the normalized data and timestamp forms; CSV is a presentation export.
fn safe_cell(value: &str) -> String {
    if value.trim_start().starts_with(['=', '+', '-', '@']) || value.starts_with(['\t', '\n', '\r'])
    {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

/// Produce a CSV presentation view. A leading apostrophe protects potentially active
/// spreadsheet cells; use JSON if exact original text is required.
pub fn to_csv(timeline: &Timeline) -> Result<Vec<u8>, Error> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer
        .write_record([
            "timestamp_utc",
            "source",
            "event",
            "detail",
            "original_timestamps_json",
            "occurrences",
        ])
        .map_err(|_| Error("could not serialize timeline".into()))?;
    for e in &timeline.events {
        let originals = serde_json::to_string(&e.original_timestamps)
            .map_err(|_| Error("could not serialize timestamp forms".into()))?;
        writer
            .write_record([
                safe_cell(&e.timestamp_utc),
                safe_cell(&e.source),
                safe_cell(&e.event),
                safe_cell(&e.detail),
                safe_cell(&originals),
                e.occurrences.to_string(),
            ])
            .map_err(|_| Error("could not serialize timeline".into()))?;
    }
    writer
        .into_inner()
        .map_err(|_| Error("could not finalize CSV".into()))
}

/// Number of distinct normalized events and original occurrences in one group.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct GroupCount {
    pub unique_events: usize,
    pub occurrences: u64,
}

/// Aggregate review metadata. Detail strings are deliberately omitted.
/// Source and event labels can still be sensitive.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Summary {
    pub schema_version: u32,
    pub unique_events: usize,
    pub input_occurrences: u64,
    pub duplicate_occurrences: u64,
    pub earliest_utc: Option<String>,
    pub latest_utc: Option<String>,
    pub by_source: BTreeMap<String, GroupCount>,
    pub by_event: BTreeMap<String, GroupCount>,
}

/// Summarize a normalized timeline produced by `merge_events`.
/// Ordered maps make output independent of input file order.
pub fn summarize(timeline: &Timeline) -> Summary {
    let mut summary = Summary {
        schema_version: 1,
        unique_events: timeline.events.len(),
        input_occurrences: 0,
        duplicate_occurrences: 0,
        earliest_utc: timeline.events.first().map(|e| e.timestamp_utc.clone()),
        latest_utc: timeline.events.last().map(|e| e.timestamp_utc.clone()),
        by_source: BTreeMap::new(),
        by_event: BTreeMap::new(),
    };
    for e in &timeline.events {
        let occurrences = u64::from(e.occurrences);
        summary.input_occurrences += occurrences;
        summary.duplicate_occurrences += occurrences.saturating_sub(1);
        for group in [
            summary.by_source.entry(e.source.clone()).or_default(),
            summary.by_event.entry(e.event.clone()).or_default(),
        ] {
            group.unique_events += 1;
            group.occurrences += occurrences;
        }
    }
    summary
}

/// Serialize a summary as deterministic human-readable JSON.
pub fn summary_to_json(summary: &Summary) -> Result<Vec<u8>, Error> {
    let mut bytes = serde_json::to_vec_pretty(summary)
        .map_err(|_| Error("could not serialize summary".into()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Half-open UTC selection window: inclusive start, exclusive end.
/// An absent bound is unbounded. Offsets are normalized to UTC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeWindow {
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
}
impl TimeWindow {
    pub fn new(start: Option<&str>, end: Option<&str>) -> Result<Self, Error> {
        fn bound(value: Option<&str>) -> Result<Option<DateTime<Utc>>, Error> {
            value
                .map(|v| {
                    if v.len() > 64 {
                        return Err(Error("invalid time-window timestamp".into()));
                    }
                    parse_timestamp(v).ok_or_else(|| {
                        Error(
                            "time-window bounds require RFC3339 timestamps with known offsets"
                                .into(),
                        )
                    })
                })
                .transpose()
        }
        let start = bound(start)?;
        let end = bound(end)?;
        if matches!((&start, &end), (Some(a), Some(b)) if a >= b) {
            return Err(Error("time-window start must precede end".into()));
        }
        Ok(Self { start, end })
    }

    fn contains(&self, instant: &DateTime<Utc>) -> bool {
        self.start.as_ref().map_or(true, |a| instant >= a)
            && self.end.as_ref().map_or(true, |b| instant < b)
    }
}

/// Validate review metadata before operations accepting a public Timeline value.
/// This verifies consistency only, not provenance or authenticity.
fn checked_instants(timeline: &Timeline) -> Result<Vec<DateTime<Utc>>, Error> {
    if timeline.schema_version != 1
        || timeline.events.len() > MAX_EVENTS
        || timeline.unique_events != timeline.events.len()
    {
        return Err(Error("invalid timeline version or event count".into()));
    }
    let mut total = 0usize;
    let mut data_bytes = 0usize;
    let mut previous_key = None;
    let mut timestamps = Vec::with_capacity(timeline.events.len());
    for item in &timeline.events {
        let t = parse_timestamp(&item.timestamp_utc)
            .ok_or_else(|| Error("invalid normalized timeline timestamp".into()))?;
        if item.timestamp_utc != t.to_rfc3339_opts(SecondsFormat::Nanos, true) {
            return Err(Error(
                "timeline timestamp is not in canonical UTC form".into(),
            ));
        }
        let key = (
            t,
            item.source.as_str(),
            item.event.as_str(),
            item.detail.as_str(),
        );
        if previous_key.as_ref().is_some_and(|last| last >= &key) {
            return Err(Error(
                "timeline events are not in strictly canonical order".into(),
            ));
        }
        previous_key = Some(key);
        for (field, required) in [
            (&item.source, true),
            (&item.event, true),
            (&item.detail, false),
        ] {
            if field.len() > MAX_FIELD_BYTES
                || (required && field.trim().is_empty())
                || field.contains('\0')
            {
                return Err(Error("invalid normalized event field".into()));
            }
            data_bytes = data_bytes.saturating_add(field.len());
        }
        let occurrences = usize::try_from(item.occurrences)
            .map_err(|_| Error("invalid occurrence count".into()))?;
        total = total
            .checked_add(occurrences)
            .ok_or_else(|| Error("occurrence count overflow".into()))?;
        if occurrences == 0
            || total > MAX_EVENTS
            || item.original_timestamps.is_empty()
            || item.original_timestamps.len() > occurrences
        {
            return Err(Error("invalid timeline occurrence metadata".into()));
        }
        if item
            .original_timestamps
            .windows(2)
            .any(|pair| pair[0] >= pair[1])
        {
            return Err(Error(
                "timestamp representations must be sorted and unique".into(),
            ));
        }
        for original in &item.original_timestamps {
            if original.len() > 64 || parse_timestamp(original) != Some(t) {
                return Err(Error(
                    "original timestamp representation disagrees with normalized instant".into(),
                ));
            }
            data_bytes = data_bytes.saturating_add(original.len());
        }
        if data_bytes > MAX_TOTAL_INPUT_BYTES {
            return Err(Error("normalized timeline data exceeds 64 MiB".into()));
        }
        timestamps.push(t);
    }
    if total != timeline.input_events {
        return Err(Error("timeline count does not match occurrences".into()));
    }
    Ok(timestamps)
}

/// Select normalized events in a half-open time window, preserving original timestamp
/// representations, occurrence metadata and order. Counts are recomputed for the subset.
pub fn filter_timeline(timeline: &Timeline, window: &TimeWindow) -> Result<Timeline, Error> {
    let timestamps = checked_instants(timeline)?;
    let events: Vec<_> = timeline
        .events
        .iter()
        .zip(timestamps)
        .filter(|(_, t)| window.contains(t))
        .map(|(event, _)| event.clone())
        .collect();
    let input_events = events.iter().map(|e| e.occurrences as usize).sum();
    Ok(Timeline {
        schema_version: 1,
        input_events,
        unique_events: events.len(),
        events,
    })
}

/// Observed timestamp bounds for a source label. These are not coverage guarantees.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SourceObservation {
    pub unique_events: usize,
    pub occurrences: u64,
    pub earliest_utc: String,
    pub latest_utc: String,
}

/// Structural timing and duplicate observations from provided input only.
/// No event details or attacker/anomaly inference.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QualityReport {
    pub schema_version: u32,
    pub unique_events: usize,
    pub input_occurrences: usize,
    pub duplicate_groups: usize,
    pub timestamp_alias_groups: usize,
    pub simultaneous_instant_groups: usize,
    pub distinct_instants: usize,
    pub largest_observed_gap_seconds_floor: Option<u64>,
    pub by_source: BTreeMap<String, SourceObservation>,
}

/// Review normalized input structure and observed timestamp gaps.
/// A gap does not imply missing telemetry. A simultaneous group is not suspicious.
pub fn quality_report(timeline: &Timeline) -> Result<QualityReport, Error> {
    let instants = checked_instants(timeline)?;
    let mut report = QualityReport {
        schema_version: 1,
        unique_events: timeline.unique_events,
        input_occurrences: timeline.input_events,
        duplicate_groups: 0,
        timestamp_alias_groups: 0,
        simultaneous_instant_groups: 0,
        distinct_instants: 0,
        largest_observed_gap_seconds_floor: None,
        by_source: BTreeMap::new(),
    };
    let mut previous: Option<DateTime<Utc>> = None;
    let mut group_size = 0usize;
    for (e, instant) in timeline.events.iter().zip(instants) {
        if e.occurrences > 1 {
            report.duplicate_groups += 1;
        }
        if e.original_timestamps.len() > 1 {
            report.timestamp_alias_groups += 1;
        }
        if let Some(prev) = previous {
            if prev == instant {
                group_size += 1;
            } else {
                if group_size > 1 {
                    report.simultaneous_instant_groups += 1;
                }
                let seconds = instant.signed_duration_since(prev).num_seconds() as u64;
                report.largest_observed_gap_seconds_floor = Some(
                    report
                        .largest_observed_gap_seconds_floor
                        .unwrap_or(0)
                        .max(seconds),
                );
                report.distinct_instants += 1;
                group_size = 1;
            }
        } else {
            report.distinct_instants = 1;
            group_size = 1;
        }
        previous = Some(instant);
        let source =
            report
                .by_source
                .entry(e.source.clone())
                .or_insert_with(|| SourceObservation {
                    unique_events: 0,
                    occurrences: 0,
                    earliest_utc: e.timestamp_utc.clone(),
                    latest_utc: e.timestamp_utc.clone(),
                });
        source.unique_events += 1;
        source.occurrences += u64::from(e.occurrences);
        source.latest_utc = e.timestamp_utc.clone();
    }
    if group_size > 1 {
        report.simultaneous_instant_groups += 1;
    }
    Ok(report)
}

/// Serialize structural timing observations to deterministic JSON.
pub fn quality_to_json(report: &QualityReport) -> Result<Vec<u8>, Error> {
    let mut bytes = serde_json::to_vec_pretty(report)
        .map_err(|_| Error("could not serialize quality report".into()))?;
    bytes.push(b'\n');
    Ok(bytes)
}
