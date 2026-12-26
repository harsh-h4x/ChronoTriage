# Support

Thanks for using ChronoTriage. This guide explains how to ask for help with CSV and JSON timeline normalisation, merging and reporting while keeping incident data private.

## Before opening an issue

- Read the usage guidance in [README.md](README.md).
- Check the examples in the `examples` directory and the input formats described in the `schemas` directory.
- Search the existing issues to see whether the problem has already been reported.
- Reduce the problem to the smallest synthetic CSV or JSON input that still shows it.

## Opening an issue

Use the issue templates in this repository. For a bug, include:

- the ChronoTriage command or library call you used;
- a minimal synthetic input that reproduces the problem;
- the output you expected and the output you received;
- the timestamp formats and time zones involved;
- the ChronoTriage version or commit;
- your operating system and Rust version, if you built from source;
- relevant error output with private values removed.

## Keep incident data private

Do not attach real incident exports, customer records, credentials, internal hostnames or unredacted timelines. Replace names, identifiers, addresses and timestamps with synthetic values that preserve the format needed to reproduce the bug.

## Security problems

Follow [SECURITY.md](SECURITY.md) for vulnerabilities. Do not include exploit details or sensitive incident data in a public issue.
