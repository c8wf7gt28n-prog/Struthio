// Compare real renders within a run. No snapshots lock the art to one style.
// Run from the project root after generating the Wasm player and sample tapes.
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const {createHash}=require("node:crypto");
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(api.memory.buffer);
mem.set(fs.readFileSync("assets/ink.pak"),api.plates_buf());
const read=(k,r=0)=>api.readout(k,r);
const hash=data=>createHash("sha256").update(data).digest("hex");
const play=cmd=>assert.equal(api.play(cmd),1,"Rejected command "+cmd);
const recall=t=>assert.equal(api.recall(t),1,"Cannot recall turn "+t);
function load(name){
  const b=fs.readFileSync("build/"+name+".whs");
  mem.set(b,api.savebuf());
  assert.equal(api.decode(b.length),1,name);
}
function snapshot(){
  const n=api.encode(),p=api.savebuf();
  return [api.digest(),read(0),read(3),read(4),read(5),read(281),read(431),hash(mem.subarray(p,p+n))];
}

// Reference for an already printed master. Applying this to a cutaway
// instead of combining the four light samples destroys the new screen.
function reducePrint(b){
  const out=Buffer.alloc(12480,255);
  const ink=(x,y)=>(b[100*y+(x>>3)]>>(7-(x&7)))&1;
  for(let y=0;y<240;y++)for(let x=0;x<400;x++){
    const u=2*x,v=2*y;
    const n=ink(u,v)+ink(u+1,v)+ink(u,v+1)+ink(u+1,v+1);
    if(n<=[0,2,3,1][(y%2)*2+x%2])out[52*y+1+(x>>3)]^=128>>(x&7);
  }
  return out;
}
function pixels(p,n){
  assert(p>0&&p+n<=mem.length,"Missing or invalid raster");
  // Both APIs reuse a scratch frame on the next call.
  return Buffer.from(mem.subarray(p,p+n));
}
const pop=Array.from({length:256},(_,v)=>v.toString(2).replaceAll("0","").length);
// A dark corner must stay in the same corner when the picture shrinks.
// Compare blocks of equal physical area without the legend or margins.
function tiles(b,w){
  const stride=w/8,step=w===416?2:4,pad=w===416?1:0,values=[];
  for(let y=3;y<15;y++)for(let x=0;x<25;x++){
    let count=0;
    for(let row=y*step*8;row<(y+1)*step*8;row++)
      for(let col=x*step;col<(x+1)*step;col++)
        count+=pop[b[row*stride+pad+col]];
    values.push(count/(step*step*64));
  }
  return values;
}
function details(b,w,lamp){
  const stride=w/8,small=w===416,h=small?240:480;
  let paper=0;
  for(let y=0;y<h;y++){
    if(small){
      assert.equal(b[y*stride],255,"Left margin at row "+y);
      assert.equal(b[y*stride+51],255,"Right margin at row "+y);
    }
    for(let x=0;x<stride;x++)paper+=8-pop[b[y*stride+x]];
  }
  const coverage=paper/((small?400:800)*h);
  assert(coverage>.015&&coverage<.8,"Blank or inverted cutaway at "+w);
  // Only the outer corners are clear of room geometry at these heights.
  const label=side=>{
    const rows=[],len=side?(small?7:14):(small?13:26);
    for(let y=0;y<(small?32:64);y++){
      const i=y*stride+(side?stride-len:0);
      rows.push(b.subarray(i,i+len));
    }
    const region=Buffer.concat(rows);
    assert(region.some(x=>x!==255),side?"Missing compass":"Missing address");
    return hash(region);
  };
  const result={tiles:tiles(b,w),image:hash(b),scene:hash(b.subarray(stride*h/5)),address:label(0),compass:label(1)};
  if(lamp){
    // In the SE projection, the service lamp at (244,45) meets the
    // higher crest at (624,282). Check the foot itself, not the gauge
    // or the pre-existing salt lines on the walls.
    const rows=[],step=small?2:1,offset=(small?1:0)+608/(8*step);
    for(let y=270/step;y<294/step;y++)
      rows.push(b.subarray(y*stride+offset,y*stride+offset+4/step));
    result.strand=hash(Buffer.concat(rows));
  }
  return result;
}
let pairs=0;
function cut(method,...args){
  const before=snapshot();
  const full=pixels(api[method==="place"?"view_place":method](...args),48000);
  const mini=pixels(api["small_"+method](...args),12480);
  const lamp=method==="place"&&args[0]===544&&args[1]===1;
  const f=details(full,800,lamp),m=details(mini,416,lamp);
  const old=details(reducePrint(full),416,false);
  assert.notEqual(m.scene,old.scene,method+" reused the binary print below the legend");
  assert.notEqual(m.address,old.address,method+" re-screened the address");
  assert.notEqual(m.compass,old.compass,method+" re-screened the compass");
  assert.deepEqual(snapshot(),before,method+" changed the game or its journal");
  pairs++;
  return [f,m];
}
function master(method,...args){
  const before=snapshot();
  const full=pixels(api[method](...args),48000),mini=pixels(api["small_"+method](...args),12480);
  assert.equal(hash(mini),hash(reducePrint(full)),"A room screen leaked into a printed master");
  assert.deepEqual(snapshot(),before);
}
function changed(a,b,why){
  for(const k of [0,1]){
    assert.equal(a[k].address,b[k].address,why+" address drift");
    assert.equal(a[k].compass,b[k].compass,why+" compass drift");
    assert.notEqual(a[k].scene,b[k].scene,why+" left the room unchanged at "+(k?416:800));
  }
}

// In this dry basement one quarter hour changes the recorded light,
// with no water or high-water mark on either side of that turn.
load("The-Watershed");
const street=cut("section_frame",14,3);
assert.deepEqual(cut("place",14,3),street);
assert.equal(api.small_section_frame(511,0),0,"Unseen cutaway visible");
const start=read(4),light=read(246,609),dry=cut("place",609,0);
assert.equal(read(242,609),0);
play(803);
assert.equal(read(242,609),0);
assert.notEqual(read(246,609),light);
const later=cut("place",609,0);
changed(dry,later,"Quarter-hour exposure");
recall(start);
assert.deepEqual(cut("place",609,0),dry);
recall(start+1);
assert.deepEqual(cut("place",609,0),later);

// Matched branches. Launch a pulse in this district or next door. After
// six hours the water and clock agree but a higher crest survives at 544.
// An unrelated room must be identical on both branches.
function flood(origin){
  load("The-Watershed");
  play(48000+origin);play(803);play(803);
  const during=read(4),mm=read(241,544),wave=cut("place",544,1);
  play(805);
  assert.equal(read(264,544),0);
  const end=read(4),room=cut("place",544,1),control=cut("place",2047,1);
  recall(during);
  assert.deepEqual(cut("place",544,1),wave);
  recall(end);
  assert.deepEqual(cut("place",544,1),room);
  return {mm,wave,room,control,crest:read(242,544),conditions:[read(3),read(241,544),read(246,544)]};
}
const high=flood(16),low=flood(47);
assert(high.mm>low.mm&&high.crest>low.crest);
assert.deepEqual(high.conditions,low.conditions);
changed(high.wave,low.wave,"Water depth");
changed(high.room,low.room,"Receded flood");
assert.deepEqual(high.control,low.control,"Flood altered an unrelated district");
for(const k of [0,1]){
  assert.notEqual(high.room[k].strand,low.room[k].strand,"Missing salt line at the lamp foot");
  // A changed exposure or active flood should affect a broader area
  // than the marks left when the water recedes.
  const altered=(a,b)=>a[k].tiles.filter((v,i)=>v!==b[k].tiles[i]).length;
  const residue=altered(high.room,low.room);
  assert(altered(high.wave,low.wave)>residue&&altered(dry,later)>residue);
}

// Public views of the same subject must agree with the final journal
// record, even when portraits and unrelated addresses intervene.
load("Four-Nights");
for(const who of [0,1]){
  const r=read(who?283:0),last=read(281)-1;
  assert.equal(api.round_step(last,who?4:2),r);
  const current=cut("place",r,2);
  cut("round_frame",1,1-who,0);
  assert.deepEqual(cut("round_frame",last,who,2),current);
}
load("First-Spring");
const earlier=11,returning=330,final=read(431)-1,end=read(4);
assert.equal(api.year_step(earlier,2),api.year_step(returning,2));
assert.equal(api.year_step(earlier,7),api.year_step(returning,7));
const angles=[0,1,2,3].map(v=>cut("year_frame",earlier,0,v));
for(const k of [0,1]){
  const unique=key=>new Set(angles.map(pair=>pair[k][key])).size;
  assert.equal(unique("address"),1);
  assert.equal(unique("compass"),4);
  assert.equal(unique("scene"),4);
}
for(const [full,mini] of angles){
  const distance=a=>a.tiles.reduce((sum,v,i)=>sum+(v-mini.tiles[i])**2,0);
  assert.equal(distance(full),Math.min(...angles.map(([a])=>distance(a))),"Mismatched compact camera");
}
const back=cut("year_frame",returning,0,0);
changed(angles[0],back,"Last Landing return");
master("year_frame",earlier,2,1);
const live=cut("place",read(0),2);
assert.deepEqual(cut("frame",45),live);
master("frame",200);
assert.deepEqual(cut("year_frame",final,0,2),live);
recall(api.year_step(earlier,17));
const past=snapshot();
assert.equal(api.small_year_frame(returning,0,0),0,"Future visible after rewind");
assert.equal(api.small_place(2048,0),0);
assert.equal(api.small_round_frame(-1,0,0),0);
assert.deepEqual(snapshot(),past);
assert.deepEqual(cut("year_frame",earlier,0,0),angles[0]);
recall(end);
assert.deepEqual(cut("year_frame",returning,0,0),back);
load("First-Spring");
assert.deepEqual(cut("year_frame",earlier,0,3),angles[3]);
console.log("Engravings OK · "+pairs+" full and compact pairs, four bearings, dry light, matched floods, journal recall and print isolation.");
