#!/usr/bin/env python3
"""Prepare docs/api/openapi.json for OpenAPI Generator client codegen.

Mutations are **codegen-only** (written to an output path); the committed
OpenAPI inventory is unchanged.

1. Ensure ``info.license.identifier`` is set (AGPL-3.0-only) so validators that
   expect OAS 3.1 license identifiers do not fail when validation is enabled.
2. Uniquify duplicate ``operationId`` values with a stable path-derived suffix
   (``{oid}__{path_suffix}``). Duplicate ids in the live ApiDoc cause TypeScript
   star-export collisions and SpecValidationException without
   ``--skip-validate-spec``.
3. Rename known operationIds that collide with schema names used as request
   parameter types (e.g. ``import_preview`` → ``ImportPreviewRequest`` vs the
   ``ImportPreviewRequest`` model).
"""

from __future__ import annotations

import argparse
import json
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any


# operationId → codegen-only replacement (must not collide with a schema name
# after PascalCase conversion used by typescript-fetch request interfaces).
OPERATION_ID_RENAMES: dict[str, str] = {
    # ConfigApi request interface would be ImportPreviewRequest; that name is
    # already a components.schemas model used by the imports preview body.
    "import_preview": "import_preview_admin_config",
}


def path_suffix(path: str) -> str:
    parts = [
        p
        for p in path.strip("/").split("/")
        if p and not (p.startswith("{") and p.endswith("}"))
    ]
    if parts[:2] == ["api", "v1"]:
        parts = parts[2:]
    return "_".join(parts[:4]) if parts else "op"


def uniquify_operation_ids(spec: dict[str, Any]) -> list[str]:
    buckets: dict[str, list[tuple[str, str, dict[str, Any]]]] = defaultdict(list)
    for path, methods in (spec.get("paths") or {}).items():
        if not isinstance(methods, dict):
            continue
        for method, op in methods.items():
            if method.startswith("x-") or not isinstance(op, dict):
                continue
            oid = op.get("operationId")
            if isinstance(oid, str) and oid:
                buckets[oid].append((path, method, op))

    renames: list[str] = []
    for oid, items in sorted(buckets.items()):
        if len(items) <= 1:
            continue
        for path, method, op in items:
            new_oid = f"{oid}__{path_suffix(path)}"
            op["operationId"] = new_oid
            renames.append(f"{method.upper()} {path}: {oid} -> {new_oid}")
    return renames


def apply_fixed_renames(spec: dict[str, Any]) -> list[str]:
    renames: list[str] = []
    for path, methods in (spec.get("paths") or {}).items():
        if not isinstance(methods, dict):
            continue
        for method, op in methods.items():
            if method.startswith("x-") or not isinstance(op, dict):
                continue
            oid = op.get("operationId")
            if oid in OPERATION_ID_RENAMES:
                new_oid = OPERATION_ID_RENAMES[oid]
                op["operationId"] = new_oid
                renames.append(f"{method.upper()} {path}: {oid} -> {new_oid}")
    return renames


def ensure_license(spec: dict[str, Any]) -> None:
    info = spec.setdefault("info", {})
    license_obj = info.setdefault("license", {})
    if not isinstance(license_obj, dict):
        license_obj = {}
        info["license"] = license_obj
    license_obj.setdefault("name", "AGPL-3.0-only")
    license_obj.setdefault("identifier", "AGPL-3.0-only")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "-i",
        "--input",
        type=Path,
        default=Path("docs/api/openapi.json"),
        help="Committed OpenAPI document",
    )
    parser.add_argument(
        "-o",
        "--output",
        type=Path,
        required=True,
        help="Preprocessed OpenAPI path for codegen only",
    )
    parser.add_argument(
        "-q",
        "--quiet",
        action="store_true",
        help="Suppress rename log lines",
    )
    args = parser.parse_args()

    if not args.input.is_file():
        print(f"error: missing OpenAPI at {args.input}", file=sys.stderr)
        return 1

    spec = json.loads(args.input.read_text(encoding="utf-8"))
    ensure_license(spec)
    fixed = apply_fixed_renames(spec)
    dups = uniquify_operation_ids(spec)

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(
        json.dumps(spec, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    if not args.quiet:
        for line in fixed + dups:
            print(f"preprocess: {line}")
        print(f"OK: wrote codegen OpenAPI → {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
