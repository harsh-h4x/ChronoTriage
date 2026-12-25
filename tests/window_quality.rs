use chronotriage::{
    filter_timeline, merge_events, quality_report, quality_to_json, Event, TimeWindow,
};

fn e(ts: &str, source: &str, event: &str, detail: &str) -> Event {
    Event {
        timestamp: ts.into(),
        source: source.into(),
        event: event.into(),
        detail: detail.into(),
    }
}

fn fixture() -> Vec<Event> {
    vec![
        e("2026-12-25T00:00:00Z", "a", "start", "synthetic"),
        e("2026-12-25T00:00:00.500Z", "b", "check", "synthetic"),
        e(
            "2026-12-25T00:00:00.500Z",
            "a",
            "check",
            "SYNTHETIC_PRIVATE_DETAIL",
        ),
        e(
            "2026-12-25T05:30:00.500+05:30",
            "a",
            "check",
            "SYNTHETIC_PRIVATE_DETAIL",
        ),
        e("2026-12-25T00:00:03.250Z", "a", "done", "synthetic"),
    ]
}

#[test]
fn offset_window_half_open_and_rebased_counts() {
    let timeline = merge_events(fixture()).unwrap();
    let window = TimeWindow::new(
        Some("2026-12-25T05:30:00.500+05:30"),
        Some("2026-12-25T00:00:03.250Z"),
    )
    .unwrap();
    let selected = filter_timeline(&timeline, &window).unwrap();
    assert_eq!(selected.unique_events, 2);
    assert_eq!(selected.input_events, 3);
    assert_eq!(selected.events[0].occurrences, 2);
    assert_eq!(selected.events[0].original_timestamps.len(), 2);
    assert_eq!(timeline.input_events, 5);
}

#[test]
fn window_open_and_empty() {
    let t = merge_events(fixture()).unwrap();
    assert_eq!(
        filter_timeline(&t, &TimeWindow::new(None, None).unwrap()).unwrap(),
        t
    );
    let empty = filter_timeline(
        &t,
        &TimeWindow::new(Some("2026-12-26T00:00:00Z"), None).unwrap(),
    )
    .unwrap();
    assert_eq!(empty.input_events, 0);
    let earlier = filter_timeline(
        &t,
        &TimeWindow::new(None, Some("2026-12-25T00:00:00.500Z")).unwrap(),
    )
    .unwrap();
    assert_eq!(earlier.input_events, 1);
}

#[test]
fn invalid_windows() {
    for invalid in [
        "2026-12-25T00:00:00",
        "2026-12-25T00:00:00-00:00",
        "9999-12-31T23:59:59-01:00",
    ] {
        assert!(TimeWindow::new(Some(invalid), None).is_err());
    }
    assert!(TimeWindow::new(
        Some("2026-12-25T00:00:00Z"),
        Some("2026-12-25T05:30:00+05:30")
    )
    .is_err());
    assert!(TimeWindow::new(Some("2026-12-26T00:00:00Z"), Some("2026-12-25T00:00:00Z")).is_err());
}
#[test]
fn quality_counts_bounds_and_floor() {
    let t = merge_events(fixture()).unwrap();
    let q = quality_report(&t).unwrap();
    assert_eq!(q.unique_events, 4);
    assert_eq!(q.input_occurrences, 5);
    assert_eq!(q.duplicate_groups, 1);
    assert_eq!(q.timestamp_alias_groups, 1);
    assert_eq!(q.simultaneous_instant_groups, 1);
    assert_eq!(q.distinct_instants, 3);
    assert_eq!(q.largest_observed_gap_seconds_floor, Some(2));
    assert_eq!(q.by_source["a"].occurrences, 4);
    assert_eq!(
        q.by_source["a"].earliest_utc,
        "2026-12-25T00:00:00.000000000Z"
    );
    assert_eq!(
        q.by_source["a"].latest_utc,
        "2026-12-25T00:00:03.250000000Z"
    );
    assert!(!String::from_utf8_lossy(&quality_to_json(&q).unwrap())
        .contains("SYNTHETIC_PRIVATE_DETAIL"));
}
#[test]
fn quality_empty_single_and_simultaneous() {
    let empty = quality_report(&merge_events(Vec::new()).unwrap()).unwrap();
    assert_eq!(empty.distinct_instants, 0);
    assert_eq!(empty.largest_observed_gap_seconds_floor, None);
    let a = e("2026-12-25T00:00:00Z", "x", "a", "");
    let b = e("2026-12-25T00:00:00Z", "x", "b", "");
    let q = quality_report(&merge_events([a, b]).unwrap()).unwrap();
    assert_eq!(q.simultaneous_instant_groups, 1);
    assert_eq!(q.distinct_instants, 1);
    assert_eq!(q.largest_observed_gap_seconds_floor, None);
}
#[test]
fn quality_order_independent() {
    let forward = merge_events(fixture()).unwrap();
    let mut rows = fixture();
    rows.reverse();
    let reverse = merge_events(rows).unwrap();
    assert_eq!(
        quality_to_json(&quality_report(&forward).unwrap()).unwrap(),
        quality_to_json(&quality_report(&reverse).unwrap()).unwrap()
    );
}
#[test]
fn public_api_rejects_inconsistent_timelines() {
    let mut t = merge_events(fixture()).unwrap();
    t.events[0].occurrences = 0;
    assert!(quality_report(&t).is_err());
    assert!(filter_timeline(&t, &TimeWindow::new(None, None).unwrap()).is_err());
    let mut t = merge_events(fixture()).unwrap();
    t.events.reverse();
    assert!(quality_report(&t).is_err());
    let mut t = merge_events(fixture()).unwrap();
    t.events[0].timestamp_utc = "2026-12-25T00:00:00-00:00".into();
    assert!(quality_report(&t).is_err());
}
#[test]
fn utc_year_boundary_rejected() {
    assert!(merge_events([e("9999-12-31T23:59:59-01:00", "a", "test", "")]).is_err());
    assert!(merge_events([e("0000-01-01T00:00:00+01:00", "a", "test", "")]).is_err());
}

#[test]
fn mismatched_original_timestamp_rejected() {
    let mut t = merge_events(fixture()).unwrap();
    t.events[0].original_timestamps[0] = "2026-12-24T00:00:00Z".into();
    assert!(quality_report(&t).is_err());
    let mut t = merge_events(fixture()).unwrap();
    t.events[1].original_timestamps[1] = t.events[1].original_timestamps[0].clone();
    assert!(quality_report(&t).is_err());
}
#[test]
fn duplicate_keys_and_overlong_labels_rejected() {
    let mut t = merge_events(fixture()).unwrap();
    let copy = t.events[0].clone();
    t.events.insert(0, copy);
    t.unique_events += 1;
    t.input_events += 1;
    assert!(quality_report(&t).is_err());
    let mut t = merge_events(fixture()).unwrap();
    t.events[0].source = "x".repeat(chronotriage::MAX_FIELD_BYTES + 1);
    assert!(quality_report(&t).is_err());
}
