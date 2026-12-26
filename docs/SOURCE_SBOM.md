# ChronoTriage source dependency SBOM — v0.3.0

[Download CycloneDX 1.6 JSON](sbom/chronotriage-v0.3.0-source.cdx.json).

This is a **real source-lockfile dependency inventory**, generated from the released ChronoTriage v0.3.0 source, not example data. It covers all package records and dependency edges represented in the release's Cargo.lock, including transitive and build-related crates; the lockfile does not distinguish per-platform, feature-selected or installed binary dependencies.

| Evidence | Value |
|---|---|
| Release source | [v0.3.0](https://github.com/harsh-h4x/ChronoTriage/tree/v0.3.0) |
| Pinned source commit | [6eee2334b07f1ab1909f83830b50ab486cf28be4](https://github.com/harsh-h4x/ChronoTriage/commit/6eee2334b07f1ab1909f83830b50ab486cf28be4) |
| Cargo.lock Git blob | `583378481e2ac629d9eeb9fde9f670366ef9f04c` |
| Cargo.toml Git blob | `5b8948c44dc27ccb223a1fb96835f910be132ad4` |
| Cargo.lock SHA-256 | `ccfc27ffaff213897996f5f32d931de533043857ec26bf0c2756607e676dce85` |
| CycloneDX file SHA-256 | `ffbfbba927318248465056be6f08e82a4a4a056345bff754d53fc07e34c2b21f` |
| Inventory | 17 registry crates, one local application, 18 graph nodes, 27 edges |

Each registry entry includes exact version, package URL (PURL), and SHA-256 of the crate archive **as recorded in Cargo.lock**. No crate archives were downloaded or independently hashed. No vulnerability or third-party license assertions are made, no dependency code was executed to derive the inventory, and the root application is not asserted to be published on crates.io.

## Reproduce offline

From a local Git checkout containing the pinned release commit and the current generator (Python 3.11+; standard library only):

```sh
git show 6eee2334b07f1ab1909f83830b50ab486cf28be4:Cargo.lock > pinned-Cargo.lock
git show 6eee2334b07f1ab1909f83830b50ab486cf28be4:Cargo.toml > pinned-Cargo.toml
python scripts/generate_source_sbom.py \
  --lock pinned-Cargo.lock --manifest pinned-Cargo.toml \
  --source-ref v0.3.0 > reproduced.cdx.json
cmp reproduced.cdx.json docs/sbom/chronotriage-v0.3.0-source.cdx.json
sha256sum reproduced.cdx.json
```

The generator accepts only a version-4 Cargo.lock with a single local application and crates.io registry entries with valid checksums. Unsupported sources, unresolved or ambiguous edges and duplicate identities are rejected. It parses data, never invokes Cargo, resolves registry content, runs dependencies, or scans systems. The source-ref label is supplied by the operator and must match the independently verified inputs. Timestamp and random serial number are omitted for byte-for-byte reproduction.

## Validation performed

- Compared Cargo.lock and Cargo.toml bytes with their Git blobs in the tagged source and exact pinned commit.
- Ran the generator twice; outputs were byte identical.
- Independently compared all 17 registry crate versions, PURLs and archive checksum fields, all 18 graph nodes, and all 27 dependency edges to the lockfile.
- Rejected deliberately invalid checksum, unknown registry, unresolved dependency and unsupported lockfile version in local negative tests.
- Validated the JSON document with Python jsonschema's Draft 7 validator using the [official CycloneDX 1.6 JSON schema](https://github.com/CycloneDX/specification/blob/1.6/schema/bom-1.6.schema.json) and its referenced schemas, downloaded as a separate validation input. Validation itself resolved the three schemas locally and did not access dependency registries.

Validation schema SHA-256 values (retrieved from the official 1.6 specification branch):

- `bom-1.6.schema.json`: `3e92dddbc30cf7f6a02b80f0942b1a4cfd4fb1c26f1dfc4310afa9d613cafb93`
- `jsf-0.82.schema.json`: `8bae002c25e723db7ee1f26afde680ae1a2b1a8f6b4b4b0fd65dc3becb090aae`
- `spdx.schema.json`: `baa9d3bd1ed57b6751b0887edead6b5063ff53ff7429cf85d476c6c94af0166e`

This document is **not** an installed-binary SBOM, production SBOM, vulnerability report, signed attestation, supply-chain guarantee or license audit. Compiler, OS, GitHub Actions and other build/deployment infrastructure are outside its scope. Generate distinct evidence for each actual distributed artifact before making those broader claims. See [dependency guidance](../DEPENDENCIES.md).
