# Contributing to ChronoTriage

We welcome focused bug fixes, interoperability improvements, accessibility, library ergonomics, and synthetic test cases for authorized offline review.

1. Open an issue or discussion with a reproducible, synthetic example.
2. Fork, implement one focused change, and add regression tests.
3. Run `cargo fmt --all -- --check`, `cargo test --locked`, and `cargo package --locked`.
4. Submit a PR describing observed results and limitations.

Do not include real incident records, personal data, credentials, malware, or private artifacts. Use only fabricated examples. Do not expand this tool into direct live collection or remote target interrogation. For security concerns see [SECURITY.md](SECURITY.md).
