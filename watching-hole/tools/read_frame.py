"""Extract selected panel-ready art or verify the shipped frame bank."""
import argparse
import hashlib
import json
from pathlib import Path

bank = Path(__file__).resolve().parents[1] / "extras" / "panel-bank"
cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("index", nargs="?", type=int)
cli.add_argument("output", nargs="?", type=Path)
cli.add_argument("--small", action="store_true")
cli.add_argument("--verify", action="store_true")
cli.add_argument("--bank", type=Path, default=bank)
args = cli.parse_args()
meta = json.loads((args.bank / "frames.json").read_text(encoding="utf8"))
source = args.bank / "frames.bin"
if meta["format"] != 1 or source.stat().st_size != meta["bytes"]:
    cli.error("Invalid bank format or file size")
rows = meta["records"]


def get(stream, row, key):
    ref = row[key]
    shape = meta[key]
    if shape != ([416, 240] if key == "small" else [800, 480]):
        cli.error("Invalid frame shape")
    size = shape[0] * shape[1] // 8
    if ref["length"] != size or not 0 <= ref["offset"] <= meta["bytes"] - size:
        cli.error("Bad frame range")
    stream.seek(ref["offset"])
    data = stream.read(size)
    if hashlib.sha256(data).hexdigest() != ref["sha256"]:
        cli.error("Frame checksum failed")
    return data


with source.open("rb") as stream:
    if args.verify:
        digest = hashlib.sha256()
        for chunk in iter(lambda: stream.read(1048576), b""):
            digest.update(chunk)
        if digest.hexdigest() != meta["sha256"]:
            cli.error("Bank checksum failed")
        for row in rows:
            for key in ("full", "small"):
                get(stream, row, key)
        print(f"Verified {len(rows):,} states at both sizes, {meta['bytes']:,} bytes.")
    else:
        if args.index is None or not 0 <= args.index < len(rows) or not args.output:
            cli.error(f"Provide a sample number from 0 to {len(rows) - 1} and a new .pbm filename")
        row = rows[args.index]
        key = "small" if args.small else "full"
        data = get(stream, row, key)
        width, height = meta[key]
        with args.output.open("xb") as dest:
            dest.write(f"P4\n{width} {height}\n".encode("ascii") + data)
        print(f"{row['code']} {row['name']}, turn {row['turn']}. Wrote {args.output}.")
