//! Reproducible synthetic-only timing smoke; no production performance claim.
use chronotriage::{filter_timeline, merge_events, quality_report, Event, TimeWindow};
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut events = Vec::new();
    for i in 0..10_000 {
        let event = Event {
            timestamp: format!(
                "2026-12-25T{:02}:{:02}:{:02}Z",
                i / 3600,
                i / 60 % 60,
                i % 60
            ),
            source: format!("synthetic-service-{}", i % 5),
            event: "status".into(),
            detail: "fabricated".into(),
        };
        if i % 10 == 0 {
            events.push(event.clone());
        }
        events.push(event);
    }
    let start = Instant::now();
    let timeline = merge_events(events)?;
    let merge_ms = start.elapsed().as_micros() as f64 / 1000.;
    assert_eq!(timeline.input_events, 11_000);
    assert_eq!(timeline.unique_events, 10_000);

    let start = Instant::now();
    let window = TimeWindow::new(Some("2026-12-25T01:00:00Z"), Some("2026-12-25T02:00:00Z"))?;
    let selected = filter_timeline(&timeline, &window)?;
    let report = quality_report(&selected)?;
    let review_ms = start.elapsed().as_micros() as f64 / 1000.;
    assert_eq!(report.unique_events, 3600);
    assert_eq!(report.input_occurrences, 3960);
    println!("11,000 input / 10,000 unique; selected 3,600 unique / 3,960 occurrences");
    println!("merge_ms={merge_ms:.3} filter_and_quality_ms={review_ms:.3}");
    Ok(())
}
