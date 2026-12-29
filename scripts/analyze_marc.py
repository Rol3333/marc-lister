#!/usr/bin/env python3
"""Structure walk + quirk report for MARC21 (ISO2709) files.

Independent of the Rust parser: walks leader lengths, directory entries
and terminators, and reports anything unusual - trailing bytes, encoding
declarations, control characters, 008 length, directory tiling.

Usage: python3 -I analyze_marc.py FILE [FILE ...]
"""
import sys

FT, RT, SF = 0x1E, 0x1D, 0x1F
WS = (0x0D, 0x0A)


def num(raw: bytes) -> int:
    return int(raw.decode("ascii"))


def walk(path: str) -> None:
    with open(path, "rb") as f:
        data = f.read()
    print(f"== {path}")
    print(f"   size {len(data)}")
    pos = 0
    records = 0
    while pos < len(data):
        start = pos
        while pos < len(data) and data[pos] in WS:
            pos += 1
        if pos >= len(data):
            if pos > start:
                print(f"   trailing CR/LF at EOF: {pos - start} bytes")
            break
        if pos > start:
            print(f"   NOTE: {pos - start} CR/LF bytes before record {records}")
        if len(data) - pos < 24:
            print(f"   ERROR: {len(data) - pos} trailing bytes: too short for a leader")
            return
        leader = data[pos:pos + 24]
        try:
            length = num(leader[0:5])
            base = num(leader[12:17])
            m0, m1 = leader[20] - 48, leader[21] - 48
        except (ValueError, UnicodeDecodeError):
            print(f"   ERROR: leader at {pos} is not numeric: {leader!r}")
            return
        entry_len = 3 + m0 + m1
        enc = {0x61: "a (UTF-8)", 0x20: "blank (MARC-8)", 0x62: "b (ANSEL)"}.get(
            leader[9], f"{leader[9]:#x} (other)")
        print(f"   record {records} @{pos}: len={length} base={base} "
              f"entry={entry_len} enc9={enc} status/type/level="
              f"{chr(leader[5])}{chr(leader[6])}{chr(leader[7])}")
        if pos + length > len(data):
            print(f"   ERROR: declared length overruns the file ({pos + length} > {len(data)})")
            return
        if data[pos + length - 1] != RT:
            print("   ERROR: declared length does not land on 0x1D")
            return
        if data[pos + base - 1] != FT:
            print(f"   ERROR: byte before base address is not 0x1E ({data[pos + base - 1]:#x})")
        dir_area = data[pos + 24:pos + base - 1]
        data_area = data[pos + base:pos + length - 1]
        if len(dir_area) % entry_len:
            print(f"   ERROR: ragged directory ({len(dir_area)} not a multiple of {entry_len})")
            return
        tags, starts, lens = [], [], []
        tiles = True
        expected = 0
        for i in range(len(dir_area) // entry_len):
            e = dir_area[i * entry_len:(i + 1) * entry_len]
            try:
                tag = e[:3].decode("ascii")
                flen = num(e[3:3 + m0])
                fstart = num(e[3 + m0:3 + m0 + m1])
            except (ValueError, UnicodeDecodeError):
                print(f"   ERROR: malformed directory entry {i}: {e!r}")
                return
            tags.append(tag)
            starts.append(fstart)
            lens.append(flen)
            if fstart != expected or fstart + flen > len(data_area) \
                    or data_area[fstart + flen - 1] != FT:
                tiles = False
            expected = fstart + flen
        print(f"   entries={len(tags)}; directory tiles the data exactly: "
              f"{tiles and expected == len(data_area)}")
        print(f"   tags: {' '.join(tags)}")
        for tag, fstart, flen in zip(tags, starts, lens):
            if tag == "008":
                print(f"   008 data length: {flen - 1} (standard is 40)")
            if tag == "245":
                field = data_area[fstart:fstart + flen - 1]
                if b"\x1fa" in field:
                    value = field.split(b"\x1fa", 1)[1].split(b"\x1f", 1)[0]
                    print(f"   245$a: {value.decode('utf-8', 'replace')!r}")
        record = data[pos:pos + length]
        bad = sorted({b for b in record
                      if b < 0x20 and b not in (FT, RT, SF) and b not in WS})
        hi = sorted({b for b in record if b >= 0x80})
        print(f"   control bytes besides 1D/1E/1F/CR/LF: {[hex(b) for b in bad] if bad else 'none'}")
        print(f"   bytes >= 0x80 (MARC-8 diacritics / UTF-8): {[hex(b) for b in hi] if hi else 'none'}")
        pos += length
        records += 1
    print(f"   records: {records}; whole file accounted for: {pos == len(data)}")


for path in sys.argv[1:]:
    walk(path)
    print()
