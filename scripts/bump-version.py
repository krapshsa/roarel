#!/usr/bin/env python3
"""Atomically bump the Cargo workspace version across Cargo.toml and Cargo.lock."""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

WORKSPACE_PACKAGES = (
    "roarel",
    "roarel-audio",
    "roarel-domain",
    "roarel-pipeline",
    "roarel-providers",
    "roarel-storage",
)

SEMVER_RE = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$")
TAG_SEMVER_RE = re.compile(r"^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$")
SECTION_HEADER_RE = re.compile(r"^[ \t]*\[([^\]]+)\][ \t]*(?:#.*)?\r?\n?$")
VERSION_LINE_RE = re.compile(r'^([ \t]*version[ \t]*=[ \t]*")([^"]+)("[ \t]*(?:#.*)?\r?\n?)$')
NAME_LINE_RE = re.compile(r'^[ \t]*name[ \t]*=[ \t]*"([^"]+)"[ \t]*(?:#.*)?\r?\n?$')
SOURCE_LINE_RE = re.compile(r'^[ \t]*source[ \t]*=')


def parse_semver(raw: str) -> tuple[int, int, int]:
    match = SEMVER_RE.match(raw)
    if not match:
        raise ValueError(f"Invalid semantic version (expected MAJOR.MINOR.PATCH): {raw!r}")
    return (int(match.group(1)), int(match.group(2)), int(match.group(3)))


def format_semver(version: tuple[int, int, int]) -> str:
    return f"{version[0]}.{version[1]}.{version[2]}"


def bump_semver(version: tuple[int, int, int], part: str) -> tuple[int, int, int]:
    major, minor, patch = version
    if part == "major":
        return (major + 1, 0, 0)
    if part == "minor":
        return (major, minor + 1, 0)
    if part == "patch":
        return (major, minor, patch + 1)
    raise ValueError(f"Unsupported bump kind: {part!r}")


def read_utf8_exact(path: Path) -> str:
    return path.read_bytes().decode("utf-8")


def atomic_write_utf8_exact(path: Path, content: str) -> None:
    data = content.encode("utf-8")
    tmp_path: Path | None = None
    try:
        with tempfile.NamedTemporaryFile(
            mode="wb",
            dir=path.parent,
            prefix=f".{path.name}.",
            suffix=".tmp",
            delete=False,
        ) as handle:
            tmp_path = Path(handle.name)
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(tmp_path, path)
    except Exception:
        if tmp_path is not None and tmp_path.exists():
            try:
                tmp_path.unlink()
            except OSError:
                pass
        raise


def process_cargo_toml(content: str, new_version: str | None = None) -> tuple[str, str]:
    lines = content.splitlines(keepends=True)
    in_workspace_package = False
    found_section = False
    found_version: str | None = None
    out_lines: list[str] = []

    for line in lines:
        section_match = SECTION_HEADER_RE.match(line)
        if section_match:
            section_name = section_match.group(1).strip()
            in_workspace_package = section_name == "workspace.package"
            if in_workspace_package:
                found_section = True
            out_lines.append(line)
            continue

        if in_workspace_package:
            version_match = VERSION_LINE_RE.match(line)
            if version_match:
                if found_version is not None:
                    raise ValueError("Multiple 'version' keys found under [workspace.package] in Cargo.toml")
                found_version = version_match.group(2)
                if new_version is not None:
                    line = f"{version_match.group(1)}{new_version}{version_match.group(3)}"
        out_lines.append(line)

    if not found_section:
        raise ValueError("Missing [workspace.package] section in Cargo.toml")
    if found_version is None:
        raise ValueError("Missing 'version' entry under [workspace.package] in Cargo.toml")

    parse_semver(found_version)
    return found_version, "".join(out_lines)


def process_cargo_lock(
    content: str,
    expected_version: str,
    new_version: str | None = None,
) -> tuple[dict[str, str], str]:
    lines = content.splitlines(keepends=True)
    target_set = set(WORKSPACE_PACKAGES)
    found_versions: dict[str, str] = {}
    out_lines: list[str] = []

    block_lines: list[str] = []
    in_package_block = False

    def flush_block() -> None:
        if not block_lines:
            return
        pkg_name: str | None = None
        pkg_version: str | None = None
        version_idx: int | None = None
        has_source = False

        for idx, blk_line in enumerate(block_lines):
            if idx == 0:
                continue
            name_match = NAME_LINE_RE.match(blk_line)
            if name_match:
                pkg_name = name_match.group(1)
                continue
            ver_match = VERSION_LINE_RE.match(blk_line)
            if ver_match:
                pkg_version = ver_match.group(2)
                version_idx = idx
                continue
            if SOURCE_LINE_RE.match(blk_line):
                has_source = True

        if pkg_name in target_set:
            if has_source:
                raise ValueError(
                    f"Workspace package {pkg_name!r} in Cargo.lock unexpectedly has a 'source' entry"
                )
            if pkg_name in found_versions:
                raise ValueError(f"Duplicate workspace package entry {pkg_name!r} in Cargo.lock")
            if pkg_version is None or version_idx is None:
                raise ValueError(f"Missing 'version' entry for {pkg_name!r} in Cargo.lock")
            if pkg_version != expected_version:
                raise ValueError(
                    f"Cargo.lock version mismatch for {pkg_name!r}: "
                    f"expected {expected_version!r} (from Cargo.toml), found {pkg_version!r}"
                )
            found_versions[pkg_name] = pkg_version
            if new_version is not None:
                ver_match = VERSION_LINE_RE.match(block_lines[version_idx])
                assert ver_match is not None
                block_lines[version_idx] = (
                    f"{ver_match.group(1)}{new_version}{ver_match.group(3)}"
                )

        out_lines.extend(block_lines)
        block_lines.clear()

    for line in lines:
        stripped = line.strip()
        if stripped == "[[package]]":
            if in_package_block:
                flush_block()
            in_package_block = True
            block_lines.append(line)
            continue

        if in_package_block:
            if stripped.startswith("[") and not stripped.startswith("[[package]]"):
                flush_block()
                in_package_block = False
                out_lines.append(line)
            else:
                block_lines.append(line)
        else:
            out_lines.append(line)

    if in_package_block:
        flush_block()

    missing = [pkg for pkg in WORKSPACE_PACKAGES if pkg not in found_versions]
    if missing:
        raise ValueError(f"Missing workspace packages in Cargo.lock: {', '.join(missing)}")

    return found_versions, "".join(out_lines)


def list_git_v_tags(repo_root: Path) -> tuple[set[str], list[tuple[int, int, int]]]:
    proc = subprocess.run(
        ["git", "tag", "--list", "v*"],
        cwd=repo_root,
        check=True,
        capture_output=True,
        text=True,
    )
    existing_tags: set[str] = set()
    tag_versions: list[tuple[int, int, int]] = []
    for raw_line in proc.stdout.splitlines():
        tag = raw_line.strip()
        if not tag:
            continue
        existing_tags.add(tag)
        match = TAG_SEMVER_RE.match(tag)
        if match:
            tag_versions.append(
                (int(match.group(1)), int(match.group(2)), int(match.group(3)))
            )
    return existing_tags, tag_versions


def build_arg_parser() -> argparse.ArgumentParser:
    default_bump = os.environ.get("INPUT_BUMP", "").strip() or "patch"
    default_version = os.environ.get("INPUT_VERSION", "").strip() or None
    default_github_output = os.environ.get("GITHUB_OUTPUT", "").strip() or None

    parser = argparse.ArgumentParser(
        description="Bump the Cargo workspace version in Cargo.toml and Cargo.lock."
    )
    parser.add_argument(
        "--bump",
        choices=("patch", "minor", "major"),
        default=default_bump,
        help="Semver component to bump when --version is not provided (default: INPUT_BUMP or 'patch').",
    )
    parser.add_argument(
        "--version",
        default=default_version,
        help="Explicit semantic version override (MAJOR.MINOR.PATCH; default: INPUT_VERSION).",
    )
    parser.add_argument(
        "--repo-root",
        default=".",
        help="Repository root containing Cargo.toml and Cargo.lock (default: '.').",
    )
    parser.add_argument(
        "--github-output",
        default=default_github_output,
        help="Path to write 'version' and 'tag' outputs (default: GITHUB_OUTPUT).",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Compute and validate the version bump without modifying any files.",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_arg_parser()
    args = parser.parse_args(argv)

    repo_root = Path(args.repo_root).resolve()
    cargo_toml_path = repo_root / "Cargo.toml"
    cargo_lock_path = repo_root / "Cargo.lock"

    if not cargo_toml_path.is_file():
        raise FileNotFoundError(f"Cargo.toml not found at {cargo_toml_path}")
    if not cargo_lock_path.is_file():
        raise FileNotFoundError(f"Cargo.lock not found at {cargo_lock_path}")

    cargo_toml_text = read_utf8_exact(cargo_toml_path)
    cargo_lock_text = read_utf8_exact(cargo_lock_path)

    current_version_str, _ = process_cargo_toml(cargo_toml_text)
    current_version = parse_semver(current_version_str)
    process_cargo_lock(cargo_lock_text, expected_version=current_version_str)

    existing_tags, tag_versions = list_git_v_tags(repo_root)
    base_version = max([current_version, *tag_versions])

    explicit_version = args.version.strip() if args.version else ""
    if explicit_version:
        target_version = parse_semver(explicit_version)
        if target_version <= base_version:
            raise ValueError(
                f"Explicit version {format_semver(target_version)} must be greater than "
                f"base version {format_semver(base_version)}"
            )
    else:
        target_version = bump_semver(base_version, args.bump)

    target_version_str = format_semver(target_version)
    new_tag = f"v{target_version_str}"

    if new_tag in existing_tags:
        raise ValueError(f"Git tag {new_tag!r} already exists")

    _, updated_cargo_toml = process_cargo_toml(cargo_toml_text, new_version=target_version_str)
    _, updated_cargo_lock = process_cargo_lock(
        cargo_lock_text,
        expected_version=current_version_str,
        new_version=target_version_str,
    )

    # Re-validate updated contents before touching disk.
    verified_toml_ver, _ = process_cargo_toml(updated_cargo_toml)
    if verified_toml_ver != target_version_str:
        raise RuntimeError("Post-update Cargo.toml verification failed")
    process_cargo_lock(updated_cargo_lock, expected_version=target_version_str)

    if args.dry_run:
        print(
            f"[dry-run] current={current_version_str} base={format_semver(base_version)} "
            f"next={target_version_str} tag={new_tag}"
        )
        return 0

    atomic_write_utf8_exact(cargo_toml_path, updated_cargo_toml)
    atomic_write_utf8_exact(cargo_lock_path, updated_cargo_lock)

    if args.github_output:
        output_path = Path(args.github_output)
        with output_path.open("a", encoding="utf-8", newline="\n") as handle:
            handle.write(f"version={target_version_str}\n")
            handle.write(f"tag={new_tag}\n")

    print(
        f"Bumped workspace version: current={current_version_str} "
        f"base={format_semver(base_version)} next={target_version_str} tag={new_tag}"
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:
        print(f"error: {exc}", file=sys.stderr)
        raise SystemExit(1)
