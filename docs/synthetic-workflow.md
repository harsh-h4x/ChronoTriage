# ChronoTriage: captured synthetic workflow

Combine sample CSV/JSON events and summarize normalized UTC timestamps and duplicate counts.

![ChronoTriage actual captured command output and exit statuses, rendered for readability](../assets/synthetic-workflow.png)

![Silent ChronoTriage replay showing real command invocation and captured output](../assets/synthetic-workflow.gif)

[Read the exact captured transcript](synthetic-workflow.txt). The image and GIF are terminal-style renders of actual command output; the GIF is a paced silent replay, not a native GUI or realtime screen recording.

## Reproduce

Linux x86_64. Source commit: `076b01aa934903f0e652dc69a34c07639bff9302`. v0.3.0 release Linux x86_64 binary; verified archive SHA-256 `aedf4a32b5c32706c39d51d874de8bc2d9c07353b7c7a2700efd12efe627c574` against the downloaded release checksum list. Runtime sources, lockfile and fixtures match tag v0.3.0.

Build with `cargo build --release --locked` (or download the linked [v0.3.0 release binary](https://github.com/harsh-h4x/ChronoTriage/releases/tag/v0.3.0)). The recording used a dedicated scratch directory with the binary at `../bin/chronotriage`. Adapt the executable path to your own installation. Run these commands from the project root:

```sh
../bin/chronotriage --version
../bin/chronotriage --summary examples/operations.csv examples/monitor.json
```

The captured commands ran with the bundled synthetic examples and returned exit codes 0, 0. Binary SHA-256: `bc7fe8d20868a15e73bd1a5e9a607a6e985da35e3899358ad85ec847e6bcae91`.

## Interpretation and limits

The release binary reads only bundled fabricated exports. Duplicate counts are not independent evidence, and timestamps do not establish or correct clock skew. Source labels and timestamps could be sensitive in real reports.

These examples are a local smoke run, not production validation or coverage guarantees.
