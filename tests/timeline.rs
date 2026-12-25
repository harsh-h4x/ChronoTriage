use chronotriage::{
    merge_events, parse_events, to_csv, to_json, Event, Format, MAX_FIELD_BYTES, MAX_INPUT_BYTES,
};

fn event(ts: &str, source: &str, kind: &str, detail: &str) -> Event {
    Event {
        timestamp: ts.into(),
        source: source.into(),
        event: kind.into(),
        detail: detail.into(),
    }
}

#[test]
fn merge_offsets_and_sort() {
    let events = vec![
        event("2026-12-25T12:00:00Z", "router", "change", "synthetic"),
        event("2026-12-25T06:20:00-05:30", "router", "change", "before"),
        event("2026-12-25T17:30:00+05:30", "router", "change", "synthetic"),
    ];
    let t = merge_events(events).unwrap();
    assert_eq!(t.input_events, 3);
    assert_eq!(t.unique_events, 2);
    assert_eq!(t.events[0].timestamp_utc, "2026-12-25T11:50:00.000000000Z");
    assert_eq!(t.events[1].occurrences, 2);
    assert_eq!(t.events[1].original_timestamps.len(), 2);
}
#[test]
fn no_merge_distinct_details_and_order_independent() {
    let a = event("2026-12-25T12:00:00Z", "app", "start", "B");
    let b = event("2026-12-25T12:00:00Z", "app", "start", "A");
    let first = to_json(&merge_events(vec![a.clone(), b.clone()]).unwrap()).unwrap();
    let second = to_json(&merge_events(vec![b, a]).unwrap()).unwrap();
    assert_eq!(first, second);
    let t = serde_json::from_slice::<chronotriage::Timeline>(&first).unwrap();
    assert_eq!(t.events[0].detail, "A");
    assert_eq!(t.unique_events, 2);
}
#[test]
fn rejects_invalid_timestamps_and_fields() {
    for ts in [
        "2026-12-25 12:00:00",
        "2026-12-25T12:00:00-00:00",
        "2026-02-30T00:00:00Z",
        "2026-12-25T12:00:60Z",
    ] {
        assert!(merge_events([event(ts, "a", "b", "")]).is_err(), "{ts}");
    }
    assert!(merge_events([event("2026-12-25T12:00:00Z", "", "b", "")]).is_err());
    assert!(merge_events([event(
        "2026-12-25T12:00:00Z",
        "a",
        "b",
        &"x".repeat(MAX_FIELD_BYTES + 1)
    )])
    .is_err());
}
#[test]
fn parses_both_formats_and_strict_schema() {
    let csv = b"source,event,timestamp,detail\napp,start,2026-12-25T12:00:00Z,\"a,b\"\n";
    let parsed = parse_events(csv, Format::Csv).unwrap();
    let json =
        br#"[{"timestamp":"2026-12-25T12:00:00Z","source":"app","event":"start","detail":"a,b"}]"#;
    assert_eq!(parsed, parse_events(json, Format::Json).unwrap());
    assert!(parse_events(b"timestamp,source,event,other\n", Format::Csv).is_err());
    assert!(parse_events(br#"[{"timestamp":"2026-12-25T12:00:00Z","source":"app","event":"start","detail":"a","other":0}]"#, Format::Json).is_err());
    assert!(parse_events(b"{bad", Format::Json).is_err());
    assert!(parse_events(&vec![b' '; MAX_INPUT_BYTES + 1], Format::Json).is_err());
}
#[test]
fn csv_spreadsheet_neutralization_json_lossless() {
    let t = merge_events([event("2026-12-25T12:00:00Z", "=test", "log", "  @test")]).unwrap();
    let csv = String::from_utf8(to_csv(&t).unwrap()).unwrap();
    assert!(csv.contains("'=test"));
    assert!(csv.contains("'  @test"));
    assert_eq!(t.events[0].source, "=test");
    assert_eq!(t.events[0].detail, "  @test");
}
#[test]
fn empty_inputs_valid() {
    let t = merge_events(parse_events(b"[]", Format::Json).unwrap()).unwrap();
    assert_eq!(t.unique_events, 0);
    assert_eq!(t.input_events, 0);
}
