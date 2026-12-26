# Dependency and release evidence

This note records declared dependencies from the repository manifests, not a vulnerability scan, security certification, signed attestation or exhaustive SBOM. Recheck it against the exact release tag being evaluated.

- Manifest: [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock)
- Runtime: Rust 2021 edition; direct crates: chrono (0.4.42-compatible, std feature), csv (1.4), serde (1.0, derive), and serde_json (1.0). Cargo.lock records the exact resolved versions and registry checksums.
- Build/test environment: CI uses Rust stable, rustfmt, Cargo locked builds/tests and, on Linux, Python 3.12 with jsonschema 4.26.0 for schema validation.

[ChronoTriage v0.3.0 source-lockfile CycloneDX SBOM](docs/SOURCE_SBOM.md) documents the exact crate dependency graph, registry checksum fields and reproducible local generation. It does not cover built artifacts or vulnerability status.

## Capture local dependency evidence

Record `rustc --version` and `cargo --version`. In an environment with the locked dependencies already cached, `cargo metadata --locked --offline --format-version 1 > cargo-metadata.json` produces local resolved metadata without fetching. Preserve Cargo.lock with the release tag.

Keep this output with the exact release commit, OS/architecture, runtime or compiler version, and SHA-256 hashes of distributed files. Dependency metadata can expose local installation paths; review or redact privacy-sensitive details before sharing. Keep development, build, and runtime inventories distinct. An empty third-party package list does not eliminate risks from the language runtime, operating system, build tools, or CI actions.

## Release review checklist

- Review intended dependency changes and their licenses against the exact manifest/lock file.
- Test an isolated clean environment with synthetic fixtures before distributing a changed version.
- Compare package and artifact SHA-256 values against a separately trusted release source; hashes alone do not prove publisher authenticity.
- Retain a machine-readable dependency inventory for each platform and distribution artifact. Do not call it a complete SBOM unless its format, scope, relationships and coverage have been validated.
- Record any real signing or provenance verification separately; do not describe unsigned release hashes as attestations.
- Follow [SECURITY.md](SECURITY.md) for private security reports. Never include customer data, credentials, or undisclosed vulnerability details in a public issue.

These notes do not change CI workflows, access permissions, repository settings, or publication authority.
