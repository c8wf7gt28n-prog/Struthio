"""Check the writing and emit a portable manuscript, the reading desk and a bank source."""
from pathlib import Path
from collections import defaultdict
from itertools import product
import csv
import json
import re
import textwrap

BASE = Path(__file__).resolve().parents[1]
OUT = BASE / "build"
OUT.mkdir(exist_ok=True)
HEAD = "id word kind forms meaning line note"
COUNT = dict(verb=(5,), noun=(2,), adjective=(1,3), adverb=(1,), pronoun=(1,))
KINDS = {"r": "Inner rooms", "d": "Outer districts", "e": "Things that happened",
         "n": "The night shift", "a":"The Second Address", "f":"The Night Ferry",
         "t":"The Fourth Place", "b":"The Deep End", "h":"Service doors",
         "v":"The Second Cup", "g":"Salt Orchard"}
DECKS = ("Dispatch","Pumpworks","Lodgings")
# The form index and prefix are shared with the reading desk.
TENSES = [["I can",0],["I",2],["I keep",4],["I've",3],["I might",0],["I'll",0]]
ids = {k: [f"{k}{i:02}" for i in range(start, start+count)]
       for k,start,count in (("r",0,16),("d",1,16),("e",0,16),("n",1,48),("l",1,16),("a",0,6),("f",0,6),("t",0,5),
                             ("b",1,6),("h",1,4),("v",1,4),("g",1,4))}
deep=ids["b"]+ids["h"]
hours=ids["v"]+ids["g"]
places = {}
index = defaultdict(list)
corpus = {}
story = []
def check(ok, msg):
    if not ok:
        raise ValueError(msg)

def read(name,header,expect):
    path = BASE / "words" / (name+".tsv")
    with path.open(encoding="ascii") as f:
        data = csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
        check(data.fieldnames==header.split(), (name,"columns",data.fieldnames))
        rows = list(data)
    for j,x in enumerate(rows,2):
        check(None not in x and all(v and v==v.strip() and v.isprintable() for v in x.values()),
              (name, j, "blank, misplaced or invalid text"))
    check([x["id"] for x in rows]==expect, (name,"bad ID order or row count"))
    return rows

def world(file):
    with (BASE / "world/data" / (file+".csv")).open(encoding="utf8") as f:
        return list(csv.DictReader(f))

def bank(key,content,prose=False):
    check(key not in corpus,key)
    check(content.isascii() and content.isprintable(),key)
    corpus[key]=content
    if prose:
        story.append(content)
        for token in re.findall(r"[a-z0-9]+(?:['-][a-z0-9]+)*", content.lower()):
            index[token].append(key)

def limited(x, field, cap):
    s=x[field].replace("|"," ")
    check(len(s.split())<=cap, (x["id"],field,cap,s))
    if field in ("note","line","body","reply"):
        check(not re.search(r"\b(pixel|screen|software|battery|device|programmer|kernel|firmware|server|processor)\b", s, re.I),
              (x["id"],"out of voice",s))

room_art=[0,5,2,6,2,7,3,10,0,5,2,7,9,3,10,5]
for n,r in enumerate(world("rooms")):
    check(int(r["id"])==n, "Room order")
    places[ids["r"][n]] = dict(code=r["code"],where=r["name"],art=room_art[n])
districts=world("districts")
check(len(districts)==16,"District order")
for n,r in enumerate(districts):
    places[ids["d"][n]] = dict(code=f"R{n+1:02}",where=r["name"],art=-1)
gates=[]
for n,x in enumerate(read("events","id origin what index test value art",ids["e"])):
    places[x["id"]] = dict(code=f"#{n+1:02}",where=x["origin"],art=int(x["art"]))
    check(x["test"] in ("min","mask"),x)
    gates.append([x["id"],int(x["what"]),int(x["index"]),x["test"],int(x["value"])])
for d,r in enumerate(districts):
    for deck,name in enumerate(DECKS):
        places[ids["n"][3*d+deck]]=dict(code=f"N{d+1:02}-{1+deck*32:02}",
            where=r["name"]+" / "+name,deck=name,art=-1)
    places[ids["l"][d]]=dict(code=f"N{d+1:02}",where=r["name"],art=-1)
for n,(name,art) in enumerate([("The saucer",173),("Laundry",186),("Cinema",189),("Glasshouse",194),("Terminus",197),("Ticket window",178)]):
    places[ids["a"][n]]=dict(code="B5-02/"+str(n),where=name,art=art)
ferry_places=[
    ("The fare",231),("Whisper Vault",252),("Weir Gardens",267),
    ("Bell Foundry",271),("The passenger",235),("The choice",236)]
check(len(ferry_places)==len(ids["f"]),"Ferry locations")
for key,(name,art) in zip(ids["f"],ferry_places):
    places[key]=dict(code="F"+key[1:],where=name,art=art)
table_places=[
    ("Across the beds",275),("The burnt corner",277),("Eight's spoon",278),
    ("Ten's paper boat",279),("The fourth cup",280)]
check(len(table_places)==len(ids["t"]),"Supper settings")
for key,(name,art) in zip(ids["t"],table_places):
    places[key]=dict(code="T"+key[1:],where=name,art=art)
views={int(v["id"]):v for v in read("deep_views","id caption description",[str(n) for n in range(289,313)])}
for x in read("deep_gates","id origin what test value art verb_art",deep):
    key=x["id"]
    step=int(key[1:]); bath=key[0]=="b"
    spec=(int(x["what"]), x["test"], int(x["value"]))
    check(spec==((104,"min",step) if bath else (110,"mask",1<<(step-1))),x)
    gates.append([key,spec[0],0,spec[1],spec[2],2])
    first,second=int(x["art"]),int(x["verb_art"])
    if bath:
        check(289<=first<=300 and 289<=second<=300,x)
    else:
        check(first==second==300+step,x)
    places[key]=dict(code=("B6-04/" if bath else "H0")+str(step),where=x["origin"],
                     art=first,plates=[first,second])
check({n for key in ids["b"] for n in places[key]["plates"]}==set(range(289,301)), "Bath illustrations")
# Each pair earns two terms. Additional history flags change pictures and
# handwriting without adding an entry or changing the player's word count.
hour_bits={"v":(155,[1,2,8,64]),"g":(140,[1,4,8,128])}
for x in read("hours_gates","id origin what value art verb_art",hours):
    key=x["id"]
    what,bits=hour_bits[key[0]]
    mask=bits[int(key[1:])-1]
    check((int(x["what"]),int(x["value"]))==(what,mask),x)
    gates.append([key,what,0,"mask",mask,2])
    first,second=int(x["art"]),int(x["verb_art"])
    places[key]=dict(code=key.upper(),where=x["origin"],art=first,plates=[first,second])
marks="trace quiet intruded recognize buried sapling bloom moth split".split()
mark_masks=[(155,4),(155,16),(155,32),(155,128),(140,2),(140,16),(140,32),(140,64),(140,256)]
for x,(what,mask) in zip(read("hours_marks","id what value",marks),mark_masks):
    check((int(x["what"]),int(x["value"]))==(what,mask),x)
    gates.append(["~"+x["id"],what,0,"mask",mask,0])
for v in read("hours_views","id requires button caption description",[str(n) for n in range(313,329)]):
    check(v["requires"] in hours+["~"+m for m in marks],v)
    views[int(v["id"])]=v
for key in hours:
    check(all(views[n]["requires"]==key for n in places[key]["plates"]),key)
for n,v in views.items():
    for field in ("caption","description"):
        bank(f"plate.{n}.{field}",v[field])
for id,p in places.items():
    bank(id+".place",p["where"])
    low,high={"a":(173,201),"f":(229,273),"t":(273,289),"b":(289,301),"h":(301,305),"v":(313,321),"g":(321,329)}.get(id[0],(-1,15))
    check(low<=p["art"]<high,id)

entries=[]
words=set()
forms=set()
for k,file in (("r","rooms"),("d","districts"),("e","earned"),("n","night"),("a","address"),("f","ferry"),("t","table"),("bh","deep"),("vg","hours")):
    keys = ids[k] if k=="e" else [i+s for c in k for i in ids[c] for s in "ab"]
    for x in read(file,HEAD,keys):
        i=x["id"]
        w=x["word"]
        f=x["forms"].split("|")
        check(w not in words and w==f[0] and len(w)<=18, i)
        check(all(re.fullmatch("[a-z]+(?: [a-z]+)*",v) for v in f), i)
        check(len(f) in COUNT[x["kind"]],i)
        check(any(re.search(r"\b"+re.escape(v)+r"\b",x["line"],re.I) for v in f),
              (i,"missing headword in speech"))
        for field,cap in (("meaning",16),("line",14),("note",72)):
            limited(x,field,cap)
        for field in HEAD.split()[1:]:
            bank(i+"."+field,x[field],field in ("meaning","line","note"))
        x.update(forms=f,place=i[:3])
        entries.append(x)
        words.add(w)
        forms.update(f)
lookup={x["id"]:x for x in entries}
margins=read("margins","id entry line note",ids["e"])
margins.extend(read("table_margins","id entry line note",[k+"a" for k in ids["t"]]))
margins.extend(read("deep_margins","id entry line note",[k+"a" for k in deep]))
margins.extend(read("hours_margins","id entry line note",[k+"a" for k in hours]))
echoes=read("hours_echoes","id entry title note",marks)
for x in echoes:
    check(x["entry"] in lookup and lookup[x["entry"]]["place"] in hours,x)
    limited(x,"note",72)
    for field in ("title","note"):
        bank("hours."+x["id"]+"."+field,x[field],True)
for x in margins:
    term=lookup[x["entry"]]
    check(x["entry"]!=x["id"],"a note cannot refer to itself")
    check(any(re.search(r"\b"+re.escape(v)+r"\b",x["line"],re.I) for v in term["forms"]),x)
    for field,cap in (("line",14),("note",72)):
        limited(x,field,cap)
        bank(x["id"]+".margin."+field,x[field],True)
papers=read("documents","id title body",ids["r"])
papers.extend(read("deep_papers","id title body",["b04","h03"]))
papers.extend(read("hours_papers","id title body",["v03","g03"]))
for x in papers:
    limited(x,"body",120)
    check(not re.search(r"\b(i|you|your|yours|me|my|we|our)\b",x["body"],re.I),x["id"])
    for field in ("title","body"):
        bank(x["id"]+"."+field,x[field],True)
letters=read("letters","id title body reply",ids["l"])
for d,x in enumerate(letters):
    x["areas"]=ids["n"][3*d:3*d+3]
    check(len(x["title"])<=36,x["id"]+" title too long")
    for field,cap in (("body",120),("reply",72)):
        limited(x,field,cap)
        check(all(p.strip() for p in x[field].split("|")),x["id"]+" empty paragraph")
    for field in ("title","body","reply"):
        bank(x["id"]+"."+field,x[field],True)
papers.extend(letters)
builder_header="id object1 object2 ending1 ending2"
builders=read("builders",builder_header,ids["r"]+ids["d"])
builders.extend(read("night_builders",builder_header,ids["n"]))
builders.extend(read("address_builders",builder_header,ids["a"]))
builders.extend(read("ferry_builders",builder_header,ids["f"]))
builders.extend(read("table_builders",builder_header,ids["t"]))
builders.extend(read("deep_builders",builder_header,deep))
builders.extend(read("hours_builders",builder_header,hours))
# Each second reading belongs to two words. Access to either one alone
# reveals neither the prose nor the other word in the browser.
cross=[]
for x in read("readings","id first second title line note",[f"w{i:02}" for i in range(1,65)]):
    pair={x["first"],x["second"]}
    check(len(pair)==2 and pair.issubset(lookup),x)
    check(not any(pair=={a["first"],a["second"]} or x["title"]==a["title"] for a in cross),x)
    for field,cap in (("title",7),("line",14),("note",88)):
        limited(x,field,cap)
        bank(x["id"]+"."+field,x[field],True)
    cross.append(x)
for x,y in zip(builders,read("afterthoughts","id object3 ending3",[b["id"] for b in builders])):
    x.update(y)
lines=set()
for n,(prefix,_) in enumerate(TENSES):
    bank(f"tense.{n}",prefix)
for x in builders:
    i=x["id"]
    v=lookup[i+"b"]
    check(v["kind"]=="verb" and lookup[i+"a"]["kind"]=="noun",i)
    for field,t in x.items():
        if field!="id":
            bank(i+"."+field,t)
    for (prefix,form),o,e in product(TENSES,("object1","object2","object3"),("ending1","ending2","ending3")):
        line=f"{prefix} {v['forms'][form]} {x[o]}. {x[e]}"
        limited(dict(line=line,id=i),"line",14)
        check(x[o][-1].isalpha() and x[e][0].isupper() and x[e][-1] in ".!?",line)
        check(len(line)<=140, line)
        check(line not in lines, ("duplicate",line))
        lines.add(line)
story_words=sum(len(s.replace("|"," ").split()) for s in story)
stats={"readings":len(cross),"echoes":len(echoes),"margins":len(margins),"words":len(entries),"forms":len(forms),"papers":len(papers),
       "letters":len(letters),"verbs":len(builders),
       "previews":len(lines),"textWords":story_words,"tokens":len(index),"rows":len(corpus)}
payload=dict(readings=cross,views=views,echoes=echoes,marks=marks,margins=margins,places=places,entries=entries,papers=papers,builders=builders,tenses=TENSES,stats=stats)
with (OUT/"Kasandras-Dictionary.tsv").open("w",encoding="ascii",newline="") as out:
    grid=csv.writer(out,delimiter="\t",lineterminator="\n")
    grid.writerow("id location origin word kind forms meaning line note".split())
    for x in sorted(entries,key=lambda a:a["word"]):
        p=places[x["place"]]
        grid.writerow([x["id"],p["code"],p["where"],x["word"],x["kind"],"|".join(x["forms"]),
                       x["meaning"],x["line"],x["note"]])
(OUT/"word-gates.json").write_text(json.dumps(gates))
(OUT/"words.json").write_text(json.dumps(payload,separators=(",",":")))
(OUT/"corpus.tsv").write_text("id\ttext\n"+"".join(f"{i}\t{v}\n" for i,v in corpus.items()))
(OUT/"concordance.tsv").write_text("word\tcount\tpassages\n"+"".join(
    f"{w}\t{len(index[w])}\t{' '.join(dict.fromkeys(index[w]))}\n" for w in sorted(index)))

def wrap(s):
    return textwrap.fill(s,width=70,break_long_words=False,break_on_hyphens=False)
ms=["THE WATCHING HOLE", "Kasandra's Word Book     /     Living Engravings     /     0.21.0",
    "",wrap("A blanket turns up on a bench with one corner folded back. Kasandra knows which way she left it. Someone is still doing a job the building stopped paying for."),"",
    wrap("The first part pairs her words with papers found in the same rooms. The second follows her out into the districts. The third gathers words she learns by living through something. It includes both choices at the glass. Read the game first to keep the discoveries a surprise."),"",
    wrap("Kas adds notes in the margins of words she knows. The small heading on each note tells you what happened before she wrote it."),"",
    wrap("Under each district a ladder leads down through Dispatch, the Pumpworks and the Lodgings. Each of the sixteen letters there has a reply in Kasandra's hand. Read them in the order you find them."),"",
    wrap("In the baths, a picture of the full pool survives the turn of a valve. The service doors collect what Kas wrote on the way back. In the illustrated book, return to the shoes after the water goes down."),"",
    wrap("The Hours Between follows two stories in the same stretch of time. By the bed Kas has a visitor. In the Salt Orchard something comes up in a trough. The small entries in her hand include the different ways the visitor can leave and the tree can grow."),"",
    "01    Sixteen rooms and the papers left there",
    "02    Sixteen districts beyond the shutter","03    Things that happened",
    "04    The night shift and sixteen undelivered letters","05    The Second Address","06    The Night Ferry","07    The Fourth Place",
    "08    The Deep End","09    Service doors","10    The Second Cup","11    Salt Orchard","12    Second readings","13    Index by word"]
found={p["id"]:p for p in papers if "areas" not in p}
for n,k in enumerate(KINDS,1):
    ms += ["","",f"{n:02}    {KINDS[k].upper()}","="*58]
    for key in ids[k]:
        p=places[key]
        ms += ["","",p["code"]+"    "+p["where"].upper(),"-"*58]
        for x in entries:
            if x["place"]!=key: continue
            ms += ["",x["word"]+"   /   "+x["kind"],wrap(x["meaning"])]
            if len(x["forms"])>1:
                ms += ["    "+"  /  ".join(dict.fromkeys(x["forms"]))]
            ms += ["",wrap('"'+x["line"]+'"'),"",wrap(x["note"])]
            for echo in echoes:
                if echo["entry"]==x["id"]:
                    ms += ["","    In her hand    /    "+echo["title"],"",wrap(echo["note"])]
            for margin in margins:
                if margin["entry"]==x["id"]:
                    ms += ["","    In the margin    /    "+places[lookup[margin["id"]]["place"]]["where"],"",
                           wrap('"'+margin["line"]+'"'),"",wrap(margin["note"])]
        if key in found:
            paper=found[key]
            ms += ["","FOUND PAPER    /    "+paper["title"],""]
            ms += ["\n\n".join(wrap(piece) for piece in paper["body"].split("|"))]
        if k=="n" and int(key[1:])%3==0:
            letter=letters[int(key[1:])//3-1]
            ms += ["","NIGHT POST    /    "+letter["title"],""]
            ms += ["\n\n".join(wrap(piece) for piece in letter["body"].split("|"))]
            ms += ["","KASANDRA'S REPLY",""]
            ms += ["\n\n".join(wrap(piece) for piece in letter["reply"].split("|"))]
ms += ["","","12    SECOND READINGS","="*58,"",
       wrap("Sometimes a word will wait for another word. By the time they meet I've forgotten what I meant by the first one. I've put them here together so I can have another go.")]
for x in cross:
    a,b=(lookup[x[k]] for k in ("first","second"))
    ms += ["","",x["title"].upper(),"   /   ".join([a['word'],b['word']]),"",wrap('"'+x["line"]+'"'),"",wrap(x["note"])]
ms += ["","","13    INDEX BY WORD","="*58,""]
for x in sorted(entries,key=lambda x:x["word"]):
    p=places[x["place"]]
    ms.append(f"{x['word']:<18}  {p['code']:<7}  {p['where']}")
(OUT/"Kasandras-Word-Book.txt").write_text("\n".join(ms)+"\n",encoding="utf8")
print("Word book validated",stats)
