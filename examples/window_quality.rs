use chronotriage::{
    filter_timeline, merge_events, parse_events, quality_report, quality_to_json, Format,
    TimeWindow,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let events = parse_events(include_bytes!("quality.csv"), Format::Csv)?;
    let timeline = merge_events(events)?;
    let window = TimeWindow::new(
        Some("2026-12-25T00:00:00.500Z"),
        Some("2026-12-25T00:00:03.250Z"),
    )?;
    let selected = filter_timeline(&timeline, &window)?;
    let report = quality_report(&selected)?;
    assert_eq!(report.input_occurrences, 3);
    println!("{}", String::from_utf8(quality_to_json(&report)?)?);
    Ok(())
}
