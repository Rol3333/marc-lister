#!/usr/bin/env python3
"""Generate src/marc/marc8_table.rs from pymarc's MARC-8 mapping data.

The mapping data itself comes from the Library of Congress MARC-8 code
tables (US government work, public domain), as vendored by pymarc
(https://github.com/edsu/pymarc, BSD-2-Clause) in pymarc/marc8_mapping.py.

Download the input once:

    curl -sfL -o /tmp/marc8_mapping.py \\
      https://raw.githubusercontent.com/edsu/pymarc/master/pymarc/marc8_mapping.py

Then regenerate:

    python3 -I scripts/gen_marc8_table.py /tmp/marc8_mapping.py

The EACC set (charset 0x31, Chinese/Japanese/Korean, thousands of
multibyte entries) is deliberately NOT generated: MARC Lister shows EACC
content as replacement characters with a visible notice (see
src/marc/marc8.rs). All single-byte sets are included.
"""

import hashlib
import re
import sys
from pathlib import Path

# charset id -> (name, include?)
SETS = [
    (0x42, "Basic Latin (ASCII)"),
    (0x45, "Extended Latin (ANSEL)"),
    (0x32, "Basic Hebrew"),
    (0x33, "Basic Arabic"),
    (0x34, "Extended Arabic"),
    (0x4E, "Basic Cyrillic"),
    (0x51, "Extended Cyrillic"),
    (0x53, "Basic Greek"),
    (0x62, "Subscripts"),
    (0x67, "Greek Symbols"),
    (0x70, "Superscripts"),
]

ENTRY = re.compile(
    r"^\s*(0x[0-9A-Fa-f]{2}):\s*\(\s*(0x[0-9A-Fa-f]+)\s*,\s*(\d)\s*\)"
)

# Structural control bytes, excluded from the generated table: 0x1B is the
# escape byte (handled by the decoder's state machine), and 0x1D/0x1E/0x1F
# are the record/field/subfield separators (consumed by the record parser
# before any value is decoded). The LC table maps them to themselves as
# "unlikely to occur" fallbacks; they can never reach the mapping here.
STRUCTURAL_BYTES = {0x1B, 0x1D, 0x1E, 0x1F}


def parse_mapping(path: str) -> dict:
    """Extract {charset_id: [(byte, unicode, combining), ...]}."""
    text = Path(path).read_text(encoding="utf-8")
    charsets = {}
    current = None
    for line in text.splitlines():
        m = re.match(r"^CHARSET_([0-9A-Fa-f]{2}) = \{", line)
        if m:
            current = int(m.group(1), 16)
            charsets[current] = []
            continue
        if line.startswith("}"):
            current = None
            continue
        if current is None:
            continue
        e = ENTRY.match(line)
        if e:
            charsets[current].append(
                (int(e.group(1), 16), int(e.group(2), 16), e.group(3) == "1")
            )
    return charsets


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    source = Path(sys.argv[1])
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    charsets = parse_mapping(str(source))

    out = []
    out.append("//! MARC-8 -> Unicode mapping table. GENERATED - DO NOT EDIT.")
    out.append("//!")
    out.append("//! Regenerate with scripts/gen_marc8_table.py. Source data: the")
    out.append("//! Library of Congress MARC-8 code tables (US government work,")
    out.append("//! public domain), as vendored by pymarc (BSD-2-Clause) in")
    out.append("//! pymarc/marc8_mapping.py, sha256 " + digest[:16] + "....")
    out.append("//!")
    out.append("//! The EACC set (charset 0x31, Chinese/Japanese/Korean) is not")
    out.append("//! included: the decoder shows EACC content as replacement")
    out.append("//! characters with a visible notice.")
    out.append("")
    out.append("/// One mapped byte: the MARC-8 byte, its Unicode character, and")
    out.append("/// whether it is a combining mark (applies to the FOLLOWING base")
    out.append("/// character, per MARC-8).")
    out.append("pub struct Mapping {")
    out.append("    pub byte: u8,")
    out.append("    pub ch: char,")
    out.append("    pub combining: bool,")
    out.append("}")
    out.append("")
    out.append("/// The single-byte charset with MARC-8 designation id, if MARC Lister")
    out.append("/// knows it. 0x31 (EACC) is known but not mapped (see the module docs).")
    out.append("pub fn charset(id: u8) -> Option<&'static [Mapping]> {")
    out.append("    match id {")
    for cid, name in SETS:
        const = "C" + format(cid, "02X")
        out.append(f"        0x{cid:02X} => Some(&{const}), // {name}")
    out.append("        _ => None,")
    out.append("    }")
    out.append("}")
    out.append("")
    for cid, name in SETS:
        const = "C" + format(cid, "02X")
        out.append(f"/// {name} (designation 0x{cid:02X}).")
        # rustfmt is skipped: it would explode each one-line entry into
        # five lines (one per field), quadrupling the file. The table is
        # generated, so the generator's layout is canonical.
        out.append("#[rustfmt::skip]")
        out.append(f"static {const}: &[Mapping] = &[")
        for byte, uni, combining in charsets.get(cid, []):
            if byte in STRUCTURAL_BYTES:
                continue
            flag = "true" if combining else "false"
            out.append(
                f"    Mapping {{ byte: 0x{byte:02X}, ch: '\\u{{{uni:X}}}', combining: {flag} }},"
            )
        out.append("];")
        out.append("")
    Path("src/marc/marc8_table.rs").write_text("\n".join(out).rstrip("\n") + "\n", encoding="utf-8")
    total = sum(
        len([e for e in charsets.get(cid, []) if e[0] not in STRUCTURAL_BYTES])
        for cid, _ in SETS
    )
    print(f"src/marc/marc8_table.rs: {len(SETS)} charsets, {total} entries")


if __name__ == "__main__":
    main()
