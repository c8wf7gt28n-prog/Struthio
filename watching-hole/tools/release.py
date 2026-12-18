"""Reproducible standalone player and optional complete, independent transfer ZIPs."""
from base64 import b64encode
from hashlib import sha256
from io import BytesIO
from json import loads
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import argparse

root=Path(__file__).resolve().parents[1]
version="0.22.0"
folder=f"Watching-Hole-{version}"
limit=14_000_000
cli=argparse.ArgumentParser(description=__doc__)
cli.add_argument("output",nargs="?",type=Path,default=root.parent/f"Living-Engravings-{version}")
cli.add_argument("--set",action="store_true",help="Include C sources, packed editable ink, both panel indexes and offline artwork browser")
cli.add_argument("--check",action="store_true",help="Compress and verify without creating or replacing any files")
args=cli.parse_args()
dest=args.output.resolve()
if dest==root or root in dest.parents: cli.error("Use an output directory outside the project")
archives={}
engine=root/"build/watch.wasm"
# Without the engine there is nothing to compare the players with, so a stale page could ship.
if not engine.is_file(): cli.error("Build build/watch.wasm first (make html)")
wasm=b64encode(engine.read_bytes())

def ship(label,sources):
    target=dest/f"WH-{version}-{label}.zip"
    if not args.check and target.exists(): cli.error(f"Choose a new output directory. {target} already exists")
    contents={}
    for name,src in sources.items():
        if not src.is_file() or src.is_symlink(): cli.error(f"Missing or linked file {src}")
        contents[name]=src.read_bytes()
    # A copied build directory can otherwise silently ship an older renderer.
    for app in ("The-Watching-Hole.html","Panel-Press.html"):
        if app in contents and wasm and wasm not in contents[app]:
            cli.error(f"{app} does not contain the current build/watch.wasm. Rebuild it first.")
    if "Panel-Press.html" in contents:
        for size in ("256","512"):
            index=loads(contents[f"panels/{size}/frames.json"])
            if index["sha256"].encode() not in contents["Panel-Press.html"]:
                cli.error(f"Panel Press contains a different {size} MB index. Rebuild it first.")
    hashes="".join(f"{sha256(contents[k]).hexdigest()}  {k}\n" for k in sorted(contents)).encode()
    contents["MANIFEST.sha256" if label=="01-Game" else label+".sha256"]=hashes
    blob=BytesIO()
    with ZipFile(blob,"w") as archive:
        for name,data in sorted(contents.items()):
            info=ZipInfo(f"{folder}/{name}",date_time=(2026,12,18,0,0,0))
            info.create_system=3
            info.external_attr=0o100644 << 16
            archive.writestr(info,data,compress_type=ZIP_DEFLATED,compresslevel=9)
    size=blob.tell()
    if size>limit: cli.error(f"{label} is {size:,} bytes, {size-limit:,} over the 14 MB limit")
    with ZipFile(blob) as z:
        if z.testzip() or len(z.namelist())!=len(contents): raise ValueError(label)
        for name,data in contents.items():
            if z.read(folder+"/"+name)!=data: raise ValueError(name)
    archives[target]=blob.getvalue()
    print(target.name,len(contents),"files",f"{size:,} bytes",sha256(archives[target]).hexdigest())

dirs={"world","game","legacy-core","tests","tools","browser","assets","docs","reference","words"}
files={"README.md","HARDWARE-HOLD.md","BUILD-REPORT.md","Makefile","The-Watching-Hole.html",
       "Kasandras-Word-Book.html","assets/ink.pak","words/rooms.tsv","words/districts.tsv",
       "words/earned.tsv","words/margins.tsv","words/events.tsv","words/builders.tsv","words/documents.tsv",
       "words/letters.tsv","words/night.tsv","words/night_builders.tsv"}
files.update("extras/panel-bank/"+n+".whs" for n in
    ("After-the-shutter","tour","Night-Bell","Grand-Tour","Four-Letters","Last-Round","Night-Shift","One-Key","Two-Keys","Supper","Pilot"))
sources={name:root/name for name in files}
for d in dirs:
    for item in (root/d).rglob("*"):
        rel=item.relative_to(root)
        if any(p.startswith(".") or p in {"build","__pycache__","node_modules"} for p in rel.parts): continue
        if not item.is_file() or rel.suffix in {".o",".pyc",".zip",".pbm",".whs",".whb",".bak"}: continue
        sources[rel.as_posix()]=item
for filename in ("Kasandras-Word-Book.txt","Kasandras-Dictionary.tsv"):
    sources[filename]=root/"build"/filename
for filename in ("corpus.tsv","concordance.tsv","wordbank/dictionary.tsv","wordbank/words.bin"):
    sources["compiled/"+Path(filename).name]=root/"build"/filename
for piece in ("The-Long-Years","First-Spring","Four-Years","The-Inner-Life","A-Pipe-Could-Do-That","Three-Photographs","The-White-Lie","The-Other-Chair","From-This-Side",
              "The-House-Key","Before-the-Cut","The-Parcel-Lift","The-Night-Rounds","Four-Nights","The-Watershed","Water-in-the-Post","The-Second-Cup","Salt-Orchard","Sixteen-Trees","Her-First-Day","A-Month-Apart","Hourly-Returns","One-Long-Absence",
              "The-Tin-Mouse","A-Sky-Indoors","The-Short-Way","Last-Star","First-Letter","The-Seventeenth-Light","A-Place-of-Their-Own"):
    sources["extras/panel-bank/"+piece+".whs"]=root/"build"/(piece+".whs")
sources["extras/panel-bank/The-Deep-End.whs"]=root/"build/The-Deep-End.whs"
sources["extras/panel-bank/The-Long-Way.whs"]=root/"build/The-Long-Way.whs"
sources["extras/panel-bank/Six-Minutes.whs"]=root/"build/Six-Minutes.whs"
sources["extras/panel-bank/Second-Address.whs"]=root/"build/Second-Address.whs"
player={k:v for k,v in sources.items() if k in ("The-Watching-Hole.html","README.md","BUILD-REPORT.md","HARDWARE-HOLD.md") or k.endswith(".whs")}
player["docs/THE-HOURS-BETWEEN.md"]=sources["docs/THE-HOURS-BETWEEN.md"]
player["docs/A-LIFE-OF-HER-OWN.md"]=sources["docs/A-LIFE-OF-HER-OWN.md"]
player["docs/THE-TIN-MOUSE.md"]=sources["docs/THE-TIN-MOUSE.md"]
player["docs/THE-WATERSHED.md"]=sources["docs/THE-WATERSHED.md"]
player["docs/THE-NIGHT-ROUNDS.md"]=sources["docs/THE-NIGHT-ROUNDS.md"]
player["docs/THE-HOUSE-KEY.md"]=sources["docs/THE-HOUSE-KEY.md"]
player["docs/THE-INNER-LIFE.md"]=sources["docs/THE-INNER-LIFE.md"]
for name in ("docs/THE-LONG-YEARS.md","docs/BACKUPS.md","docs/SECOND-READINGS.md","docs/LIVING-ENGRAVINGS.md"):player[name]=sources[name]
ship("01-Game",player)
if args.set:
    art={"Panel-Press.html":root/"build/Panel-Press.html",
         "PANEL-GUIDE.md":root/"docs/PANEL-GUIDE.md",
         "docs/LIVING-ENGRAVINGS.md":sources["docs/LIVING-ENGRAVINGS.md"],
         "masters/plates.txt":root/"assets/plates.txt"}
    code={k:v for k,v in sources.items() if k not in player or k.endswith(".whs") or k.endswith(".md")}
    for k in list(code):
        if k.startswith(("compiled/","reference/")) or k in ("Kasandras-Dictionary.tsv","Kasandras-Word-Book.txt"): art[k]=code.pop(k)
    for size,bank in (("256","panel-256"),("512","panel-bank")):
        src=root/"build"/bank
        for name in ("frames.json","Grand-Tour.whs","tour.whs","Night-Bell.whs","Quiet-Round.whs","Knock-Round.whs","One-Key.whs","Two-Keys.whs","Pilot.whs","Supper.whs","One-Knock.whs","The-Cloth.whs","Deep-End.whs","Hours.whs","Her-Path.whs","Winding-Key.whs"):
            art["panels/"+size+"/"+name]=src/name
    art["The-Watershed.whs"]=root/"build/The-Watershed.whs"
    art["Water-in-the-Post.whs"]=root/"build/Water-in-the-Post.whs"
    for name in ("Four-Years.png","Four-Years.whs","The-Other-Chair.whs","From-This-Side.whs","The-Other-Chair.png","The-Last-Door.png","The-House-Key.whs","Before-the-Cut.whs","The-Parcel-Lift.whs","The-Night-Rounds.whs","Four-Nights.whs"):
        art[name]=root/"build"/name
    # Optional prints. The reels that make them need ImageMagick 7 and the fonts they were drawn with.
    for name in ("The-House-Key.png","The-Cat-Came-Back.png"):
        if (root/"build"/name).is_file():art[name]=root/"build"/name
    ship("02-Panels",art)
    ship("03-Source",code)


# Finish checking the entire set before writing even the first part.
if not args.check:
    dest.mkdir(exist_ok=True,parents=True)
    for target,data in archives.items():
        with target.open("xb") as output:
            output.write(data)
        if target.read_bytes()!=data:
            raise OSError(f"Failed to verify written archive {target.name}")
