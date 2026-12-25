//! Offline incident timeline transformation; no collection, networking or source mutation.
use chrono::{DateTime, SecondsFormat, Timelike, Utc};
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
    Some(dt.with_timezone(&Utc))
}
fn validate_event(e: &Event, index: usize) -> Result<(), Error> {
    if e.timestamp.len() > 64 || parse_timestamp(&e.timestamp).is_none() {
        return Err(Error(format!("event {index}: timestamp must be RFC3339 with a known offset; leap seconds unsupported")));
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
