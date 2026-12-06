#!/usr/bin/env python3
"""Post-process generated API clients (license / private markers)."""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path


def patch_typescript_package(path: Path, version: str) -> None:
    data = json.loads(path.read_text(encoding="utf-8"))
    data["name"] = "@vulyk/client"
    data["version"] = version
    data["private"] = True
    data["license"] = "AGPL-3.0-only"
    data["description"] = (
        "Generated Vulyk HTTP API client (typescript-fetch). "
        "Not published to npm from this repository."
    )
    data["repository"] = {
        "type": "git",
        "url": "https://github.com/Ihor-Meat-Proxy/Vulyk.git",
        "directory": "clients/typescript",
    }
    scripts = data.get("scripts") or {}
    scripts.pop("prepare", None)
    data["scripts"] = scripts
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def patch_python_pyproject(path: Path, version: str) -> None:
    text = path.read_text(encoding="utf-8")
    text = re.sub(
        r'(?m)^version\s*=\s*["\'].*["\']',
        f'version = "{version}"',
        text,
        count=1,
    )
    # Prefer SPDX AGPL-3.0-only; generators often emit AGPL-3.0.
    text = re.sub(
        r'(?m)^license\s*=\s*\{\s*text\s*=\s*["\'][^"\']*["\']\s*\}',
        'license = { text = "AGPL-3.0-only" }',
        text,
        count=1,
    )
    # README.md is renamed to GENERATOR.md by generate-clients.sh.
    text = re.sub(
        r'(?m)^readme\s*=\s*["\']README\.md["\']',
        'readme = "GENERATOR.md"',
        text,
        count=1,
    )
    if "Private :: Do Not Upload" not in text:
        # Insert a classifiers table when the generator omitted one.
        if "classifiers = [" not in text:
            text = text.replace(
                "requires-python",
                'classifiers = [\n'
                '  "Private :: Do Not Upload",\n'
                '  "License :: OSI Approved :: GNU Affero General Public License v3",\n'
                "]\nrequires-python",
                1,
            )
        else:
            text = text.replace(
                "classifiers = [",
                'classifiers = [\n'
                '    "Private :: Do Not Upload",\n'
                '    "License :: OSI Approved :: GNU Affero General Public License v3",',
                1,
            )
    path.write_text(text, encoding="utf-8")


def patch_java_api_client(path: Path) -> None:
    """Prefer TLSv1.2 over generic TLS in the okhttp ApiClient SSL setup."""
    text = path.read_text(encoding="utf-8")
    updated = text.replace(
        'SSLContext.getInstance("TLS")',
        'SSLContext.getInstance("TLSv1.2")',
    )
    if updated == text:
        # Already patched or generator changed the call site.
        return
    path.write_text(updated, encoding="utf-8")


# typescript-fetch may import multipart-only schemas it never emits as models
# (e.g. ImportMultipartRequest). Drop those import blocks so tsc smoke passes.
_IMPORT_BLOCK = re.compile(
    r"^import \{[^{}]*\} from '\.\./models/([^']+)';\n",
    re.MULTILINE | re.DOTALL,
)


def strip_missing_typescript_model_imports(ts_root: Path) -> int:
    models_dir = ts_root / "src" / "models"
    apis_dir = ts_root / "src" / "apis"
    if not models_dir.is_dir() or not apis_dir.is_dir():
        print(f"error: expected src/models and src/apis under {ts_root}", file=sys.stderr)
        return 1
    present = {p.stem for p in models_dir.glob("*.ts")}
    removed = 0
    for api in sorted(apis_dir.glob("*.ts")):
        text = api.read_text(encoding="utf-8")

        def drop_if_missing(match: re.Match[str]) -> str:
            nonlocal removed
            name = match.group(1)
            if name in present or name == "index":
                return match.group(0)
            removed += 1
            return ""

        updated = _IMPORT_BLOCK.sub(drop_if_missing, text)
        if updated != text:
            api.write_text(updated, encoding="utf-8")
    if removed:
        print(f"postprocess: dropped {removed} missing model import(s) under {apis_dir}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "kind",
        choices=(
            "typescript-package",
            "typescript-apis",
            "python-pyproject",
            "java-api-client",
        ),
    )
    parser.add_argument("path", type=Path)
    parser.add_argument("version", nargs="?", default="")
    args = parser.parse_args()
    if args.kind == "typescript-apis":
        if not args.path.is_dir():
            print(f"error: missing directory {args.path}", file=sys.stderr)
            return 1
        return strip_missing_typescript_model_imports(args.path)
    if not args.path.is_file():
        print(f"error: missing {args.path}", file=sys.stderr)
        return 1
    if args.kind == "typescript-package":
        if not args.version:
            print("error: version required for typescript-package", file=sys.stderr)
            return 1
        patch_typescript_package(args.path, args.version)
    elif args.kind == "python-pyproject":
        if not args.version:
            print("error: version required for python-pyproject", file=sys.stderr)
            return 1
        patch_python_pyproject(args.path, args.version)
    else:
        patch_java_api_client(args.path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
