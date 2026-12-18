// Compare the text of a stop at the time it happened and later, after
// other routes, weather and furniture have been added to the same world.
"use strict";
const fs=require("node:fs"),vm=require("node:vm"),assert=require("node:assert/strict");
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(api.memory.buffer),tape=fs.readFileSync("extras/panel-bank/Two-Keys.whs");
const {rooms,districts}=require("../build/atlas.json"),read=(k,r=0)=>api.readout(k,r);
const {roundLine,roomLife,roundJobs}=vm.runInNewContext(
  ["place_voice","round_voice"].map(name=>fs.readFileSync("browser/"+name+".js","utf8")).join("\n")+
  "\n;({roundLine,roomLife,roundJobs})",{rooms,districts,read,api}
);
const go=c=>assert.equal(api.play(c),1,"command "+c);
const step=(i,k)=>api.round_step(i,k);
assert.equal(roundJobs.length,10);
const check=(s,max)=>{
  assert(s&&s===s.trim()&&s.length<=240,s);
  assert(!/undefined|NaN|@|[{}<>:;]|  |\n|\b-1\b/.test(s),s);
  assert(/[.?!]$/.test(s)&&s.split(/[.?!]/).length<=max+1,s);
};
const roomsNow=()=>rooms.map(({id})=>{
  const note=roomLife(id);
  check(note,2);
  return note;
});
const jobs=new Set(),decks=new Set(),notes=new Set();
let steps=0;
for(const mode of [0,810,811,812]){
  mem.set(tape,api.savebuf());assert.equal(api.decode(tape.length),1);
  [712,752,761,802].forEach(go);
  const base=read(4);
  assert.equal(roundLine(0),"");assert.equal(roomLife(0),"");
  go(806);assert.equal(read(280),1);assert.equal(read(281),0);
  if(mode)go(mode);
  const opening=roomsNow();
  for(const i of [-1,0,2.5,NaN,undefined])assert.equal(roundLine(i),"");
  for(const r of [-1,2048,2.5,NaN,undefined])assert.equal(roomLife(r),"");
  go(817);
  const day=read(4),n=read(281),first=Array.from({length:n},(_,i)=>roundLine(i)),addresses=roomsNow();
  assert.equal(n,96);
  assert.notDeepEqual(opening,addresses);
  go(1024+72*60);
  const end=read(4),h=api.digest(),pages=roomsNow();
  assert.equal(read(281),384);
  const lines=Array.from({length:read(281)},(_,i)=>{
    const s=roundLine(i);
    check(s,3);steps++;
    jobs.add(step(i,6));decks.add(read(232,step(i,2)));notes.add(s);
    assert.equal(roundLine(i),s);
    if(i<n)assert.equal(s,first[i]);
    return s;
  });
  assert.equal(api.digest(),h);
  assert.equal(roundLine(lines.length),"");
  assert(api.recall(base));assert.equal(roundLine(1),"");assert.equal(roomLife(0),"");
  assert(api.recall(day));assert.equal(roundLine(n),"");assert.deepEqual(roomsNow(),addresses);
  for(let i=n-1;i>=0;i--)assert.equal(roundLine(i),first[i]);
  assert(api.recall(end));assert.equal(api.digest(),h);
  const size=api.encode();assert(api.decode(size));
  assert.deepEqual(roomsNow(),pages);
  for(let i=lines.length-1;i>=0;i--)assert.equal(roundLine(i),lines[i]);
}
assert(jobs.size>=6&&decks.size===4&&notes.size>=300);
console.log("Night writing passed.",steps,"steps,",notes.size,"different entries,",jobs.size,"kinds of activity, all 4 decks, recall and replay.");
