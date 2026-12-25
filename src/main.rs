use chronotriage::{
    merge_events, parse_events, summarize, summary_to_json, to_csv, to_json, Format, MAX_EVENTS,
    MAX_INPUT_BYTES, MAX_TOTAL_INPUT_BYTES,
};
use std::{
    env,
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "ChronoTriage: offline incident timeline organizer\n\nUsage: chronotriage [--format json|csv] [--summary] [--output PATH] FILE.csv|FILE.json ...\n       chronotriage --help | --version\n\nInputs must be regular local files and contain the documented event schema.\nJSON preserves field text and timestamp representations; CSV neutralizes spreadsheet-active text. Output defaults to stdout.\nSummary mode emits JSON counts/time bounds without event details. Source/event labels remain.\nExisting output files are never overwritten. Use -- before paths starting with '-'.\n";

fn read_input(path: &Path) -> Result<Vec<u8>, String> {
    let m = std::fs::symlink_metadata(path).map_err(|_| "cannot stat input".to_owned())?;
    if !m.is_file() || m.len() > MAX_INPUT_BYTES as u64 {
        return Err("input must be a regular file <= 16 MiB (no symlinks)".into());
    }
    let f = File::open(path).map_err(|_| "cannot open input".to_owned())?;
    if !f
        .metadata()
        .map_err(|_| "cannot stat opened file")?
        .is_file()
    {
        return Err("input must be a regular file".into());
    }
    let mut data = Vec::new();
    f.take((MAX_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|_| "cannot read input")?;
    if data.len() > MAX_INPUT_BYTES {
        return Err("input exceeds 16 MiB".into());
    }
    Ok(data)
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut output = None;
    let mut format = Format::Json;
    let mut summary = false;
    let mut paths = Vec::new();
    let mut positional = false;
    while let Some(arg) = args.next() {
        match (positional, arg.to_str()) {
            (false, Some("--help" | "-h")) => {
                print!("{HELP}");
                return Ok(());
            }
            (false, Some("--version" | "-V")) => {
                println!("chronotriage {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            (false, Some("--")) => positional = true,
            (false, Some("--format")) => {
                format = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("json") => Format::Json,
                    Some("csv") => Format::Csv,
                    _ => return Err("--format expects json or csv".into()),
                }
            }
            (false, Some("--summary")) => summary = true,
            (false, Some("--output")) => {
                if output.is_some() {
                    return Err("--output specified twice".into());
                }
                output = Some(PathBuf::from(args.next().ok_or("--output needs a path")?));
            }
            (false, Some(s)) if s.starts_with('-') => {
                return Err("unknown option (use --help)".into())
            }
            _ => paths.push(PathBuf::from(arg)),
        }
        if paths.len() > 64 {
            return Err("max 64 input files".into());
        }
    }
    if summary && format == Format::Csv {
        return Err("--summary is available only in JSON format".into());
    }
    if paths.is_empty() {
        return Err("at least one input path is required (use --help)".into());
    }
    let mut events = Vec::new();
    let mut total = 0usize;
    for (i, path) in paths.iter().enumerate() {
        let input_format = match path
            .extension()
            .and_then(|x| x.to_str())
            .map(|x| x.to_ascii_lowercase())
            .as_deref()
        {
            Some("csv") => Format::Csv,
            Some("json") => Format::Json,
            _ => return Err(format!("input {}: extension must be csv or json", i + 1)),
        };
        let bytes = read_input(path).map_err(|e| format!("input {}: {e}", i + 1))?;
        total += bytes.len();
        if total > MAX_TOTAL_INPUT_BYTES {
            return Err("total raw input exceeds 64 MiB".into());
        }
        let mut parsed =
            parse_events(&bytes, input_format).map_err(|e| format!("input {}: {e}", i + 1))?;
        if events.len() + parsed.len() > MAX_EVENTS {
            return Err("event limit exceeded".into());
        }
        events.append(&mut parsed);
    }
    let timeline = merge_events(events).map_err(|e| e.to_string())?;
    let result = if summary {
        summary_to_json(&summarize(&timeline))
    } else {
        match format {
            Format::Json => to_json(&timeline),
            Format::Csv => to_csv(&timeline),
        }
    }
    .map_err(|e| e.to_string())?;
    if let Some(path) = output {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|_| "could not create new output; existing files are never overwritten")?;
        f.write_all(&result)
            .map_err(|_| "output write failed; partial file may remain")?;
        f.sync_all().map_err(|_| "output sync failed")?;
    } else {
        io::stdout()
            .lock()
            .write_all(&result)
            .map_err(|_| "stdout write failed")?;
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("chronotriage: {e}");
            ExitCode::from(2)
        }
    }
}
