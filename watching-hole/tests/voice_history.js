// Exercise a deliberately repetitive assignment and a long diary. Open
// every earlier entry in reverse order after adding another six days.
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict"),vm=require("node:vm");
const engine=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(engine.memory.buffer),{rooms,districts}=require("../build/atlas.json");
const read=(k,r=0)=>engine.readout(k,r);
let limit=Infinity;
const bounded=f=>(i,k)=>{assert.ok(i<=limit,"Prose read a future event");return f(i,k)};
const api={episode:bounded(engine.episode),round_step:bounded(engine.round_step)};
const {roundLine,lifeLine,lifeTitle}=vm.runInNewContext(
  ["place_voice","round_voice","life_lines"].map(n=>fs.readFileSync("browser/"+n+".js","utf8")).join("\n")+
  "\n;({roundLine,lifeLine,lifeTitle})",{rooms,districts,api,read});
function load(name){
  const tape=fs.readFileSync("extras/panel-bank/"+name+".whs");
  mem.set(tape,engine.savebuf());assert.equal(engine.decode(tape.length),1);
}
function check(line,n){
  const hash=engine.digest();
  const pages=Array.from({length:n},(_,i)=>{
    limit=i;const s=line(i);
    assert(s.length>0&&s.length<=240&&s.split(/[.!?]/).length<=4,s);
    assert(!/undefined|NaN|[#{}<>:;]|  |\n/.test(s),s);
    return s;
  });
  for(let i=n-1;i>=0;i--){limit=i;assert.equal(line(i),pages[i])}
  assert.equal(engine.digest(),hash);
  return pages;
}
load("A-Month-Apart");
const month=check(lifeLine,744);
for(let i=0;i<744;i++){limit=i;assert.ok(lifeTitle(i))}
const sentences=new Set(month.flatMap(s=>s.split(/[.!?]/).map(v=>v.trim()).filter(Boolean)));
assert.ok(sentences.size>810);
load("The-Night-Rounds");
const go=c=>assert.equal(engine.play(c),1);
go(811);go(1024+6*1440);
const earlier=check(roundLine,576);
go(1024+6*1440);
const pages=check(roundLine,1152);
assert.deepEqual(earlier,pages.slice(0,576));
const lead=pages.map(s=>s.split(/[.!?]/)[0]);
let repeated=0,full=0;
for(let i=0;i<pages.length;i++){
  if(lead.slice(Math.max(0,i-10),i).includes(lead[i]))repeated++;
  if(pages.slice(Math.max(0,i-20),i).includes(pages[i]))full++;
}
assert.ok(repeated<30&&full<10);
console.log("744 diary hours,",sentences.size,"distinct sentences. Across 1152 stops,",repeated,"openings repeated in ten stops and",full,"pages repeated in twenty.");
