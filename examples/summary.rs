use chronotriage::{merge_events, parse_events, summarize, summary_to_json, Format};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // Synthetic events only. Every timestamp carries an explicit time-zone
    // offset, so the result does not depend on the local time zone.
    // The repeated login row is a duplicate: the timeline keeps one event
    // and records the extra sighting in its occurrence count.
    // Source labels appear in the summary, so use synthetic labels here
    // and never put real names or other sensitive labels in an example.
    let input = concat!(
        "timestamp,source,actor,action,detail\n",
        "2026-01-01T09:00:00+00:00,synthetic-source-a,alice,login,ok\n",
        "2026-01-01T09:00:00+00:00,synthetic-source-a,alice,login,ok\n",
        "2026-01-01T10:30:00+01:00,synthetic-source-b,bob,logout,ok\n",
    );

    let events = parse_events(input.as_bytes(), Format::Csv)?;
    let timeline = merge_events(events);
    let summary = summarize(&timeline);
    println!("{}", String::from_utf8(summary_to_json(&summary)?)?);
    Ok(())
}
