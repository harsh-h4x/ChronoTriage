#!/usr/bin/env python3
"""Export a deterministic CycloneDX 1.6 source dependency inventory from Cargo.lock.

Supports a single local application and crates.io registry lockfile entries.
It never runs Cargo, fetches crates, reads environment variables, or scans.
Requires Python 3.11+ (stdlib tomllib).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import tomllib
from pathlib import Path
from urllib.parse import quote

REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
SCHEMA = "http://cyclonedx.org/schema/bom-1.6.schema.json"
MAX_INPUT = 8 * 1024 * 1024
NAME = re.compile(r"[A-Za-z0-9_-]+")
VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.+-]+)?")


def read_toml(path: Path) -> tuple[bytes, dict]:
    with path.open("rb") as handle:
        data = handle.read(MAX_INPUT + 1)
    if len(data) > MAX_INPUT:
        raise ValueError("TOML input exceeds the size limit")
    return data, tomllib.loads(data.decode("utf-8"))


def purl(name: str, version: str) -> str:
    return f"pkg:cargo/{quote(name, safe='-._~')}@{quote(version, safe='-._~')}"


def record_identity(record: dict) -> tuple[str, str]:
    name, version = record["name"], record["version"]
    if not NAME.fullmatch(name) or not VERSION.fullmatch(version):
        raise ValueError(f"Unsupported name or version: {name!r}")
    return name, version


def resolve_dependency(value: str, entries: list[dict]) -> dict:
    # Cargo.lock may qualify a name by version and source when ambiguous.
    matches = []
    for record in entries:
        name, version = record_identity(record)
        spellings = {name, f"{name} {version}"}
        if record.get("source"):
            spellings.add(f"{name} {version} ({record['source']})")
        if value in spellings:
            matches.append(record)
    if len(matches) != 1:
        raise ValueError(f"Unsupported or ambiguous dependency entry: {value!r}")
    return matches[0]


def build(lock_path: Path, manifest_path: Path, source_ref: str) -> dict:
    lock_bytes, lock = read_toml(lock_path)
    _, manifest = read_toml(manifest_path)
    if lock.get("version") != 4:
        raise ValueError("Only Cargo.lock format version 4 is supported")
    entries = lock["package"]
    root_name, root_version = record_identity(manifest["package"])
    seen: set[str] = set()
    roots = []
    components = []
    refs: dict[tuple[str, str], str] = {}
    for record in entries:
        name, version = record_identity(record)
        if "source" not in record:
            if (name, version) != (root_name, root_version):
                raise ValueError("Extra local/workspace crate unsupported")
            root_ref = f"local:{name}@{version}"
            roots.append(root_ref)
            ref = root_ref
        else:
            if record["source"] != REGISTRY:
                raise ValueError("Unsupported non-crates.io dependency source")
            checksum = record.get("checksum", "")
            if not re.fullmatch(r"[0-9a-f]{64}", checksum):
                raise ValueError("Missing or invalid registry archive SHA-256")
            ref = purl(name, version)
            components.append({
                "type": "library",
                "bom-ref": ref,
                "name": name,
                "version": version,
                "purl": ref,
                "hashes": [{"alg": "SHA-256", "content": checksum}],
            })
        if ref in seen or (name, version) in refs:
            raise ValueError("Duplicate package identity")
        seen.add(ref)
        refs[(name, version)] = ref
    if len(roots) != 1:
        raise ValueError("Expected one local application matching Cargo.toml")
    root_ref = roots[0]
    dependencies = []
    for record in entries:
        targets = []
        for dep in record.get("dependencies", []):
            resolved = resolve_dependency(dep, entries)
            targets.append(refs[record_identity(resolved)])
        if len(targets) != len(set(targets)):
            raise ValueError("Duplicate dependency edge")
        dependencies.append({
            "ref": refs[record_identity(record)],
            "dependsOn": sorted(targets)
        })
    return {
        "$schema": SCHEMA,
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "version": 1,
        "metadata": {
            "component": {
                "type": "application",
                "bom-ref": root_ref,
                "name": root_name,
                "version": root_version
            },
            "properties": [
                {"name": "chronotriage:inventory:scope", "value": "Cargo.lock source dependency graph only; not a binary, release artifact, runtime or deployment SBOM"},
                {"name": "chronotriage:inventory:source-ref", "value": source_ref},
                {"name": "chronotriage:inventory:lockfile-sha256", "value": hashlib.sha256(lock_bytes).hexdigest()},
                {"name": "chronotriage:inventory:checksum-scope", "value": "Registry archive SHA-256 values copied from Cargo.lock; archive bytes were not retrieved or verified"},
                {"name": "chronotriage:inventory:limitations", "value": "No feature/platform selection, license determination, installed binary evidence, vulnerability status or provenance assertion"}
            ]
        },
        "components": sorted(components, key=lambda item: item["bom-ref"]),
        "dependencies": sorted(dependencies, key=lambda item: item["ref"])
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lock", type=Path, default=Path("Cargo.lock"))
    parser.add_argument("--manifest", type=Path, default=Path("Cargo.toml"))
    parser.add_argument("--source-ref", required=True, help="Caller-verified source ref or release tag; not independently verified by this script")
    args = parser.parse_args()
    try:
        if not args.source_ref or len(args.source_ref) > 256:
            raise ValueError("Invalid source-ref length")
        bom = build(args.lock, args.manifest, args.source_ref)
    except (OSError, UnicodeError, ValueError, TypeError, KeyError) as exc:
        parser.error(str(exc))
    print(json.dumps(bom, indent=2, ensure_ascii=True))


if __name__ == "__main__":
    main()
