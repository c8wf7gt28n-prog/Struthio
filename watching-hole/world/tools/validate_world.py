#!/usr/bin/env python3
"""Compile the room atlas. With no output options, validate it in memory."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import re


SYSTEM = {"H3": 0, "DRAIN": 1, "POWER9": 2, "EYE": 3, "NONE": 63}
WALK = {"DOOR", "LADDER", "CRAWL", "LIFT"}
LINK = {"PIPE", "DRAIN", "SOUND", "OBSERVE", "MEMORY"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def records(root, filename, columns):
    with (root / filename).open(newline="", encoding="ascii") as stream:
        reader = csv.DictReader(stream, strict=True)
        require(reader.fieldnames == columns.split(), f"{filename} requires columns {columns}")
        for row in reader:
            require(None not in row and None not in row.values(),
                    f"{filename} line {reader.line_num} has missing or extra cells")
            yield row


def room_record(number, code, name, sector, systems, views):
    return dict(id=number, code=code, name=name, sector=sector, systems=systems, views=views)


def authored(root):
    rooms = []
    edges = []
    for row in records(root, "rooms.csv", "id code name sector views systems"):
        index = int(row["id"])
        count = int(row["views"])
        require(index == len(rooms) and index < 512, "Use sequential room IDs from zero, in order")
        require(1 <= count <= 8, f"Room {index} must declare 1 to 8 views")
        systems = row["systems"].split("|") if row["systems"] else []
        rooms.append(room_record(index, row["code"], row["name"], int(row["sector"]),
                                 systems, [None] * count))
    for row in records(root, "views.csv", "room index key purpose"):
        number = int(row["room"])
        index = int(row["index"])
        require(0 <= number < len(rooms), f"View refers to missing room {number}")
        views = rooms[number]["views"]
        require(0 <= index < len(views), f"View {number}/{index} outside declared range")
        require(views[index] is None, f"Duplicate view {number}/{index}")
        views[index] = dict(key=row["key"], purpose=row["purpose"])
    for row in records(root, "edges.csv", "from to kind system open"):
        for field in ("from", "to", "open"):
            row[field] = int(row[field])
        edges.append(row)
    return dict(rooms=rooms, edges=edges, districts=[])


def grid_links(number, count, width):
    """A Kruskal tree on a rectangular grid, plus five independent loops."""
    candidates = []
    for a in range(count):
        for b in (a + 1, a + width):
            if b < count and (b == a + width or a % width < width - 1):
                # Explicit byte ordering keeps the same routes across Python releases.
                rank = hashlib.sha256(bytes([number, a, b])).digest()
                candidates.append((rank, a, b))
    group = list(range(count))
    extras = 0
    for _, a, b in sorted(candidates):
        left, right = group[a], group[b]
        if left != right:
            group = [left if label == right else label for label in group]
        elif extras < 5:
            extras += 1
        else:
            continue
        yield a, b


def expand(root, atlas):
    rooms = atlas["rooms"]
    edges = atlas["edges"]
    motifs = list(records(root, "districts.csv", "name residue fixtures tool tokens"))
    lines = list(records(root, "observations.csv", "scene inspection"))
    landmarks = list(records(root, "landmarks.csv", "district scene inspection"))
    emblems = list(records(root, "emblems.csv", "district scene inspection"))
    require(len(rooms) == len(motifs) == 16 and len(lines) == 31,
            "Expanded atlas uses 16 authored rooms, 16 districts and 31 observation pairs")
    require([x["district"] for x in landmarks] == [m["name"] for m in motifs],
            "Street landmarks must follow the districts in R01 to R16 order")
    require([x["district"] for x in emblems] == [m["name"] for m in motifs],
            "Street emblems must follow the districts in R01 to R16 order")
    piers = list(records(root, "piers.csv", "district scene inspection"))
    require([x["district"] for x in piers] == [m["name"] for m in motifs],
            "Ferry piers must follow the district order")
    authored_streets = {1: landmarks, 16: emblems, 23: piers}

    def connect(a, b, kind="DOOR"):
        for origin, target in ((a, b), (b, a)):
            edges.append({"from": origin, "to": target, "kind": kind, "system": "NONE", "open": 1})

    for district, motif in enumerate(motifs):
        atlas["districts"].append(motif["name"])
        base = len(rooms)
        connect(district, base)
        if district:
            connect(base - 2, base)  # previous site's local 29, on the east edge
        for a, b in grid_links(district, 31, 6):
            connect(base + a, base + b)
        for site in range(31):
            # The offset avoids opening every district on a variation of one line.
            template = (authored_streets[site][district] if site in authored_streets
                        else lines[(site + 11 * district) % 31])
            views = [dict(key=k, purpose=template[k].format(**motif)) for k in ("scene", "inspection")]
            rooms.append(room_record(base + site, f"R{district + 1:02}-{site + 1:02}",
                                     f"{motif['name']} {site + 1:02}", 16 + district, [], views))

    # Append after all 512 earlier addresses and every old edge. The order of
    # a room's exits matters to the scouting routine when replaying a save.
    voices = list(records(root, "night_motifs.csv",
                          "district prefix job emblem colour sounds tip first scent station"))
    sites = list(records(root, "night_sites.csv", "deck title vista detail reverse"))
    decks = ("Dispatch", "Pumpworks", "Lodgings")
    require([x["district"] for x in voices] == atlas["districts"],
            "Night motifs must follow the districts in R01 to R16 order")
    require([x["deck"] for x in sites] == [name for name in decks for _ in range(32)],
            "Each night deck needs 32 sites, starting with its stair")
    require(all(v.strip() for row in voices for v in row.values()), "Empty night motif")
    for district, voice in enumerate(voices):
        above = 16 + 31 * district
        vocabulary = dict(motifs[district], **voice)
        for deck in range(3):
            base = len(rooms)
            connect(above, base, "LADDER")
            above = base
            for a, b in grid_links(32 + district * 3 + deck, 32, 8):
                connect(base + a, base + b)
            for site in range(32):
                # Offset the other 31 templates together, preserving the
                # relationship between what she saw, touched and left behind.
                template = 0 if site == 0 else 1 + (site - 1 + 11 * district + 7 * deck) % 31
                row = sites[32 * deck + template]
                code = f"N{district + 1:02}-{32 * deck + site + 1:02}"
                name = f"{voice['prefix']} {row['title']}"
                views = [dict(key=k, purpose=row[k].format(**vocabulary))
                         for k in ("vista", "detail", "reverse")]
                rooms.append(room_record(base + site, code, name, 32 + district * 3 + deck, [], views))
    require(len(rooms) == 2048, "Night atlas must fill 2048 addresses")


def validate(atlas):
    rooms, edges = atlas["rooms"], atlas["edges"]
    require(1 <= len(rooms) <= 2048 and len(edges) <= 6144, "Invalid room or edge count")
    require(len(set(r["code"] for r in rooms)) == len(rooms), "Duplicate room code")
    require(len(set(r["name"] for r in rooms)) == len(rooms), "Duplicate room name")
    for index, room in enumerate(rooms):
        code = room["code"]
        require(room["id"] == index and 0 <= room["sector"] < 256, f"Invalid ID or sector in {code}")
        require(re.fullmatch(r"[A-Z][0-9]{1,2}-[0-9]{2}", code), f"Bad room code {code}")
        require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9 -]{0,22}", room["name"]),
                f"Bad room name in {code} (23 bytes maximum)")
        systems = room["systems"]
        require(len(set(systems)) == len(systems) and set(systems) <= SYSTEM.keys() - {"NONE"},
                f"Invalid system membership in {code}")
        keys = set()
        for n, view in enumerate(room["views"]):
            require(view, f"Missing view {code}/{n}")
            key, caption = view["key"], view["purpose"]
            require(re.fullmatch(r"[a-z][a-z0-9_]*", key) and key not in keys,
                    f"Invalid or repeated view key {code}/{key}")
            require(caption.strip() and caption.isprintable() and len(caption) <= 70,
                    f"Caption in {code}/{key} must have 1 to 70 printable characters")
            keys.add(key)

    known = set()
    paths = {}
    neighbors = [set() for _ in rooms]
    for edge in edges:
        a, b, kind = edge["from"], edge["to"], edge["kind"]
        system, opened = edge["system"], edge["open"]
        require(0 <= a < len(rooms) and 0 <= b < len(rooms) and a != b, f"Bad endpoints {edge}")
        require(kind in WALK | LINK and system in SYSTEM and opened in (0, 1), f"Bad edge {edge}")
        require((a, b, kind) not in known, f"Duplicate edge {edge}")
        known.add((a, b, kind))
        if system != "NONE":
            require(all(system in rooms[i]["systems"] for i in (a, b)), f"Unconnected system {edge}")
        if kind in WALK:
            require((a, b) not in paths, f"Multiple walk routes for one door {edge}")
            paths[a, b] = (kind, system, opened)
            if opened:
                neighbors[a].add(b)
    for (a, b), route in paths.items():
        require(paths.get((b, a)) == route, f"Route {a} to {b} needs a matching return")
    seen = {0}
    pending = [0]
    while pending:
        more = neighbors[pending.pop()] - seen
        seen.update(more)
        pending.extend(more)
    require(len(seen) == len(rooms), f"Unreachable rooms {sorted(set(range(len(rooms))) - seen)}")


def header(atlas):
    lines = [
        "/* Generated from world/data by validate_world.py. */",
        "#ifndef WH_ATLAS_H",
        "#define WH_ATLAS_H",
        '#include "wh_world.h"',
        "static int wh_layout(wh_world *w)",
        "{",
        "    static const struct {",
        "        char code[8], name[24];",
        "        uint64_t systems;",
        "        uint8_t sector, views;",
        "    } rooms[] = {",
    ]
    for r in atlas["rooms"]:
        bits = sum(1 << SYSTEM[s] for s in r["systems"])
        lines.append('        {"%s","%s",UINT64_C(%d),%d,%d},' %
                     (r["code"], r["name"], bits, r["sector"], len(r["views"])))
    lines.extend([
        "    };",
        "    static const wh_edge links[] = {",
    ])
    for e in atlas["edges"]:
        lines.append("        {%d,%d,WH_EDGE_%s,%d,%d,0}," %
                     (e["from"], e["to"], e["kind"], SYSTEM[e["system"]], e["open"]))
    lines.extend([
        "    };",
        "    uint16_t i;",
        "    if (!w) return -1;",
        "    wh_init(w, 9u);",
        "    for (i = 0; i < sizeof rooms / sizeof rooms[0]; ++i)",
        "        if (wh_room_define(w, i, rooms[i].code, rooms[i].name, rooms[i].sector,",
        "                           rooms[i].views, rooms[i].systems)) return -2;",
        "    for (i = 0; i < sizeof links / sizeof links[0]; ++i)",
        "        if (wh_connect(w, links[i].from, links[i].to, links[i].kind,",
        "                       links[i].system, links[i].open)) return -3;",
        "    return 0;",
        "}",
        "#endif",
        "",
    ])
    return "\n".join(lines)


def captions(atlas):
    lines = ["/* Terminal edition, generated from the same observations as the browser. */",
             "static const char *const captions[][8] = {"]
    for room in atlas["rooms"]:
        lines.append("    {" + ",".join(json.dumps(v["purpose"]) for v in room["views"]) + "},")
    return "\n".join(lines + ["};", ""])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, nargs="?", default=Path("world/data"))
    parser.add_argument("--header", type=Path)
    parser.add_argument("--json", type=Path)
    parser.add_argument("--captions", type=Path)
    parser.add_argument("--expand", action="store_true")
    args = parser.parse_args()
    try:
        atlas = authored(args.root)
        validate(atlas)
        core = len(atlas["rooms"])
        if args.expand:
            expand(args.root, atlas)
            validate(atlas)
        for destination, data in ((args.header, header(atlas)),
                                  (args.captions, captions(atlas) if args.captions else ""),
                                  (args.json, json.dumps(atlas, separators=(",", ":")) + "\n")):
            if destination:
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_text(data, encoding="ascii")
    except (ValueError, OSError, KeyError, csv.Error) as error:
        parser.error(str(error))
    total = len(atlas["rooms"])
    views = sum(len(r["views"]) for r in atlas["rooms"])
    print(f"Atlas valid. {core} authored + {total - core} generated rooms, "
          f"{len(atlas['edges'])} directed edges, {views} views.")


if __name__ == "__main__":
    main()
