// Regression checks for the narrative. Run after make html.
// Only replay public actions, so we exercise the same prose as a player.
const fs=require("node:fs"),assert=require("node:assert/strict");
const engine=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(engine.memory.buffer);
const text=p=>Buffer.from(mem.slice(p,mem.indexOf(0,p))).toString();
const now=()=>text(engine.line());
const read=(n,i=0)=>engine.readout(n,i);
const start=()=>assert.equal(engine.new_game(),1);
function tape(name){
  const bytes=fs.readFileSync("extras/panel-bank/"+name+".whs");
  mem.set(bytes,engine.savebuf());
  assert.equal(engine.decode(bytes.length),1);
  return Array.from({length:read(5)},(_,i)=>read(20,i+1));
}
function act(id){
  assert.equal(engine.play(id),1,"illegal command "+id+" at "+read(5));
  return now();
}
const atlas=JSON.parse(fs.readFileSync("build/atlas.json"));
const captions=atlas.rooms.flatMap(r=>r.views.map(v=>v.purpose));
assert.equal(captions.length,5651);assert.equal(new Set(captions).size,captions.length);
for(const c of captions){
  assert(c.trim()===c && c.length<=70 && c.split(/\s+/).length<=14,c);
  assert(!/[{}]|  /.test(c),c);
}
start();
const home=tape("After-the-shutter");
act(16);assert.equal(now(),"","first street should show its own caption");
act(17);act(16);assert.equal(now(),"","return visit should keep street caption");
const replies=new Set();
for(const plate of [536,537,539]){
  start();for(const c of home){if(c>=536&&c<=540)break; act(c)}
  act(plate);replies.add(act(542));
}
assert.equal(replies.size,3);
tape("Grand-Tour");
const letters=[],tags=[];
for(let i=1;i<=read(5);i++){
  const command=read(20,i),added=read(24,i);
  if(command>=545&&command<=547&&(added&8))letters.push(text(engine.turn_text(i)));
  if(command===531&&read(21,i)===0)tags.push(added&2);
}
assert.equal(letters.length,16);assert.equal(new Set(letters).size,16);
assert(tags.includes(2)&&tags.includes(0));
const table=new Set(),wheel=new Set(),privacy=new Set(),doors=new Set();
for(const name of ["One-Key","Two-Keys"]){
  const commands=tape(name);
  for(const watch of [false,true]){
    start();
    for(const c of commands){
      act(watch&&c===532?533:c);
      if(watch&&c===534&&(read(2)&2048))act(534);
    }
    for(const cmd of [608,609,610,611,612])act(cmd);
    const route=name==="One-Key"?[2,3,4,8,12,11,15,11,12,8]:[15,11,7,3,4,8];
    for(const p of route){
      if(!engine.allowed(612+p))act(629);
      act(612+p);
      if(read(80)&~read(71)){act(513);act(630)}
    }
    act(631);
    const good=read(72);
    for(let i=0;i<8;i++)if(i!==good)doors.add(act(632+i));
    act(632+good);act(640);
    const n=engine.encode(),bytes=mem.slice(engine.savebuf(),engine.savebuf()+n);
    const line=act(641);assert(line.includes("REPLACE")&&line.includes("first two"));
    table.add(act(643));
    mem.set(bytes,engine.savebuf());assert.equal(engine.decode(n),1);
    privacy.add(act(642));act(1034);wheel.add(act(643));
    const pos=read(5);assert.equal(engine.recall(pos-2),1);assert(privacy.has(now()));
    assert.equal(engine.recall(pos),1);assert(wheel.has(now()));
  }
}
assert.equal(doors.size,8);assert.equal(table.size,2);assert.equal(wheel.size,2);assert.equal(privacy.size,2);
console.log("Prose passed. 5651 captions, three exit responses, 16 distinct letter deliveries, eight empty cabins, two privacy memories and four end scenes.");
