#!/usr/bin/env python3

import json
import math
import os
import re
import stat
import struct
import sys
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
PENDING_FILE = ROOT / "tuning-pending.json"
DEFAULTS_FILE = ROOT / "src" / "tuning.rs"
KEY_TO_CONSTANT = {
    "player_speed": "PLAYER_SPEED_DEFAULT",
    "player_health": "PLAYER_HEALTH_DEFAULT",
    "camera_viewport_width": "CAMERA_VIEWPORT_WIDTH_DEFAULT",
}


def reject_json_constant(value):
    raise ValueError(f"{value} is not a valid JSON number")


def reject_duplicate_keys(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate tuning key: {key}")
        result[key] = value
    return result


def rust_f32_literal(value, key):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise ValueError(f"{key} must have a numeric value")

    try:
        number = float(value)
        rounded = struct.unpack("!f", struct.pack("!f", number))[0]
    except (OverflowError, struct.error, ValueError) as error:
        raise ValueError(f"{key} is outside the f32 range") from error

    if not math.isfinite(number) or not math.isfinite(rounded):
        raise ValueError(f"{key} must be a finite f32 value")

    literal = format(rounded, ".9g")
    if "." not in literal and "e" not in literal.lower():
        literal += ".0"
    return literal


def update_defaults(source, overrides):
    updated = source
    for key, value in overrides.items():
        constant = KEY_TO_CONSTANT[key]
        pattern = re.compile(
            rf"(?m)^(pub const {re.escape(constant)}: f32 = )[^;\r\n]+(;)"
        )
        literal = rust_f32_literal(value, key)
        updated, replacements = pattern.subn(rf"\g<1>{literal}\g<2>", updated)
        if replacements != 1:
            raise ValueError(
                f"expected exactly one declaration for {constant}, found {replacements}"
            )
    return updated


def atomic_write(path, contents):
    descriptor, temporary_name = tempfile.mkstemp(
        prefix=f".{path.name}.", dir=path.parent
    )
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8", newline="") as temporary:
            temporary.write(contents)
        os.chmod(temporary_name, stat.S_IMODE(path.stat().st_mode))
        os.replace(temporary_name, path)
    finally:
        if os.path.exists(temporary_name):
            os.unlink(temporary_name)


def apply_pending_values():
    if not PENDING_FILE.exists():
        print("No pending tuning file.")
        return

    raw = PENDING_FILE.read_text(encoding="utf-8")
    if not raw.strip():
        print("Pending tuning file is empty.")
        return

    overrides = json.loads(
        raw,
        parse_constant=reject_json_constant,
        object_pairs_hook=reject_duplicate_keys,
    )
    if not isinstance(overrides, dict):
        raise ValueError("pending tuning data must be a JSON object")

    unknown_keys = set(overrides) - KEY_TO_CONSTANT.keys()
    if unknown_keys:
        raise ValueError(f"unknown tuning keys: {', '.join(sorted(unknown_keys))}")

    source = DEFAULTS_FILE.read_text(encoding="utf-8")
    updated = update_defaults(source, overrides)
    if updated != source:
        atomic_write(DEFAULTS_FILE, updated)

    PENDING_FILE.write_text("", encoding="utf-8")
    print(f"Applied {len(overrides)} tuning value(s) to src/tuning.rs.")


def main():
    try:
        apply_pending_values()
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"Could not apply pending tuning values: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
