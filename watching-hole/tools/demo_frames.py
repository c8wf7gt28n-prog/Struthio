"""Build a one-bit animated tour with ImageMagick 7 from an already verified bank."""
from pathlib import Path
import hashlib
import json
import subprocess
from tempfile import TemporaryDirectory

root=Path(__file__).resolve().parents[1]
bank=root/"build"/"panel-bank"
rows=json.loads((bank/"frames.json").read_bytes())["records"]

def shot(code,view,state="night"):
    return next(x for x in rows if (x["code"],x["view"],x["state"])==(code,view,state))

sequence=[(shot("N01-01",0),160),(shot("N01-01",1),145),(shot("N01-01",2),130)]
for code in ("N01-06","N01-45","N01-84"):
    sequence.extend([(shot(code,0),135),(shot(code,1),110),(shot(code,1,"ticket_taken"),80),(shot(code,2),110)])
sequence.append((shot("N01-01",0,"delivered"),160))
sequence.extend((row,80) for row in [x for x in rows if x["state"]=="workbench"][:4])
sequence.extend((row,145) for row in rows if row["state"] in ("sign","second_call","inside"))
with TemporaryDirectory() as folder, (bank/"frames.bin").open("rb") as f:
    cmd=["magick"]
    for i,(frame,delay) in enumerate(sequence):
        entry=frame["full"];f.seek(entry["offset"])
        bits=f.read(entry["length"])
        if hashlib.sha256(bits).hexdigest()!=entry["sha256"]: raise ValueError(frame["code"])
        out=Path(folder)/f"img{i}.pbm"
        out.write_bytes(b"P4\n800 480\n"+bits)
        cmd.extend(["-delay",str(delay),str(out)])
    subprocess.run(cmd+["-loop","0","-layers","Optimize",str(root/"build"/"The-Night-Post.gif")],check=True)
print(len(sequence),"one-bit captures")
