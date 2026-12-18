/* A scavenged piece changes real geometry at her chosen address. Visits and
 * the four room projections must survive an out-of-order read of her book. */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto");
const g=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(g.memory.buffer);mem.set(fs.readFileSync("assets/ink.pak"),g.plates_buf());
const read=(k,i=0)=>g.readout(k,i);
const hash=x=>{assert(x);return crypto.createHash("sha256").update(mem.subarray(x,x+48000)).digest("hex")};
const load=n=>{const x=fs.readFileSync("extras/panel-bank/"+n+".whs");mem.set(x,g.savebuf());assert.equal(g.decode(x.length),1)};
const walk=(r)=>[0,1,2,3].map(c=>hash(g.view_place(r,c)));
const go=c=>assert.equal(g.play(c),1);
assert(g.new_game());load("The-Other-Chair");
const start=read(361),end=read(5),desk=read(363),state=g.digest();
const frames=walk(desk),prints=new Set(),stills=[];
for(let i=read(418);i<read(281);i++)if(g.round_step(i,32)===2){
  const shots=[52,55,56,57].map(k=>hash(g.inner_frame(i,k)));
  for(const s of shots)prints.add(s);
  stills.push([i,shots]);
}
assert.equal(prints.size,24);
assert(g.recall(start));assert.equal(g.inner_frame(stills[0][0],52),0);
const plain=walk(desk);
assert(plain.every((s,i)=>s!==frames[i]));assert(g.recall(end));
for(const [i,shots] of stills.reverse())assert.deepEqual(shots,[52,55,56,57].map(k=>hash(g.inner_frame(i,k))));
assert.deepEqual(walk(desk),frames);assert.equal(g.digest(),state);
load("From-This-Side");
const place=[7,read(412),read(413),read(414)].filter(x=>x>=0);
const scenes=place.map(walk);assert(g.recall(read(361)));
for(const [i,r] of place.entries())assert(walk(r).every((s,j)=>scenes[i][j]!==s));
const outcomes=new Set();
for(const lag of [0,48,96,230,384]){
 load("The-Night-Rounds");
 if(lag)go(1024+lag*15);
 go(880);go(1024+10*1440);
 assert.equal(read(362),6);assert.equal(read(372),2);
 const origins=Array.from({length:6},(_,j)=>read(400,j));
 assert.equal(new Set(origins).size,6);
 outcomes.add([read(363),...origins].join(","));
}
assert.equal(outcomes.size,5);
console.log("Five different scouting histories. Four angles, 24 distinct workshop views, room changes, reverse reel and hidden future passed.");
