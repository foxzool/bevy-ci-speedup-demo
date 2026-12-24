#!/usr/bin/env python3
"""Merge guard + rest JUnit XML files and print the slowest test cases (Top N)."""

from __future__ import annotations

import argparse
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def parse_junit(path: Path, lane: str) -> tuple[list[tuple[float, str, str]], str | None]:
    if not path.exists():
        return [], f"{lane}: missing ({path.name})"
    try:
        tree = ET.parse(path)
    except ET.ParseError as exc:
        return [], f"{lane}: malformed XML ({exc})"

    rows: list[tuple[float, str, str]] = []
    for case in tree.getroot().iter("testcase"):
        classname = case.attrib.get("classname", "").strip()
        name = case.attrib.get("name", "").strip()
        full_name = f"{classname}::{name}" if classname else name
        try:
            elapsed = float(case.attrib.get("time", "0"))
        except ValueError:
            elapsed = 0.0
        rows.append((elapsed, lane, full_name))
    return rows, None


def main() -> int:
    parser = argparse.ArgumentParser(description="Summarize slowest nextest cases from JUnit XML.")
    parser.add_argument("--junit-dir", required=True, type=Path, help="Directory holding guard.xml and rest.xml")
    parser.add_argument("--top", type=int, default=15, help="Number of slowest cases to print")
    args = parser.parse_args()

    guard_rows, guard_err = parse_junit(args.junit_dir / "guard.xml", "guard")
    rest_rows, rest_err = parse_junit(args.junit_dir / "rest.xml", "rest")

    notes = [n for n in (guard_err, rest_err) if n]
    all_rows = guard_rows + rest_rows
    all_rows.sort(key=lambda r: r[0], reverse=True)

    header = f"Slowest test cases (top {min(args.top, len(all_rows))} of guard {len(guard_rows)} + rest {len(rest_rows)})"
    if notes:
        header += f" [partial: {'; '.join(notes)}]"
    print(header)

    for idx, (elapsed, lane, name) in enumerate(all_rows[: args.top], start=1):
        print(f"{idx:>2}  {elapsed:>7.3f}s {lane:<5} {name}")

    return 0


if __name__ == "__main__":
    sys.exit(main())
