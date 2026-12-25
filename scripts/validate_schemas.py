#!/usr/bin/env python3
"""Optional structural contract check using public synthetic fixtures only.
Requires jsonschema; no runtime dependency for ChronoTriage.
"""
import json
from pathlib import Path
import subprocess
import sys
from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
binary = Path(sys.argv[1]).resolve()
if not binary.is_file():
    raise SystemExit("Usage: python scripts/validate_schemas.py /path/to/chronotriage")
fixture = ROOT / "examples" / "quality.csv"
for name, args in [("timeline", []), ("summary", ["--summary"]), ("quality", ["--quality"])]:
    schema = json.loads((ROOT / "schemas" / f"{name}.schema.json").read_text())
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)
    for window in ([], ["--from", "2026-12-26T00:00:00Z"]):
        output = subprocess.check_output([str(binary), *args, *window, str(fixture)])
        validator.validate(json.loads(output))
    print(f"PASS {name}: non-empty and empty-window output")
