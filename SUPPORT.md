# Support

Start with the README, the guides in `docs`, and the synthetic inputs in `examples`. Check `CHANGELOG.md` if timeline output changed after an update.

## Reporting a problem

Search existing issues first. A useful report includes:

- the ChronoTriage version or commit and your Rust version, if building from source
- your operating system
- whether you used the CLI or the Rust library
- the exact command and flags, with private paths removed
- the smallest synthetic CSV or JSON export that reproduces the problem
- the timestamps, time zones, and source fields involved
- the report or error you received, and the timeline you expected

For merge or deduplication problems, show which events were combined or kept separate and why you expected a different result. For timestamp problems, include the original value and the normalised value.

## Protect incident data

Incident exports can contain names, addresses, hostnames, account identifiers, and sensitive event details. Do not attach real exports or reports to an issue. Replace them with invented events that preserve the timestamps, fields, and ordering needed to reproduce the problem.

## Feature requests

Open an issue describing the export format, timeline workflow, and report output you need, with a small synthetic example.

## Security and contributing

Report vulnerabilities by following `SECURITY.md`, not in a public issue. See `CONTRIBUTING.md` for development and pull request guidance.
