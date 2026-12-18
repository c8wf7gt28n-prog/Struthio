// Test the survey language against the native readings, including a rewind
// to before the survey and a pulse in the very last room of Lodgings.
"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),vm=require("node:vm");
const {rooms,districts}=require("../build/atlas.json");
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(api.memory.buffer),read=(k,r=0)=>api.readout(k,r);
const {placeName,placeVoice,terrainNames,useNames}=vm.runInNewContext(
  fs.readFileSync("browser/place_voice.js","utf8")+"\n;({placeName,placeVoice,terrainNames,useNames})",
  {rooms,districts,read}
);
const go=c=>assert.equal(api.play(c),1,"command "+c);
const tape=fs.readFileSync("extras/panel-bank/Two-Keys.whs");
mem.set(tape,api.savebuf());
assert.equal(api.decode(tape.length),1);
go(712);
const before=read(4);
assert.equal(read(230),0);
assert.equal(placeVoice(0),"");
go(802);
const survey=read(4);
assert.equal(read(230),1);
assert.equal(rooms.length,2048);
const names=rooms.map(r=>placeName(r.id));
assert.equal(new Set(names).size,2048);
for(const i of [-1,2048,1.1,NaN,null,undefined]){
  assert.equal(placeVoice(i),"");
  assert.equal(placeName(i),"");
}
const surfaces=new Set(),uses=new Set(),districtDecks=new Set(),water=new Set();
for(const {id:r,name,code} of rooms){
  if(r<16||r>=512)assert.equal(names[r],name);
  else {
    assert.notEqual(names[r],name);
    assert(!/\d/.test(names[r]),code);
  }
  assert(names[r]&&names[r].length<=23&&names[r].trim()===names[r],code);
  surfaces.add(terrainNames[read(248,r)]);
  uses.add(useNames[read(256,r)]);
  districtDecks.add(read(231,r)*4+read(232,r));
}
assert.equal(surfaces.size,8);
assert.equal(uses.size,16);
assert.equal(districtDecks.size,64);
for(const s of [...surfaces,...uses])assert(s&&typeof s==="string");
assert.equal(placeName(16),"Chalk Line");
assert.equal(placeName(17),"Half Fare");
assert.equal(placeName(32),"Blue Thread");
assert.equal(placeName(39),"Inch Stair");
assert.equal(placeName(2047),"Copper Night Bath");
function collect(){
  const h=api.digest(),cursor=read(4);
  const lines=rooms.map(({id:r,code})=>{
    const line=placeVoice(r);
    assert.equal(line,placeVoice(r),code);
    assert.equal(line.trim(),line);
    assert(line.length>45&&line.length<320,code);
    assert(!/undefined|NaN|@|[{}<>:;]|  |\n/.test(line),line);
    assert(/\b(I|me|my|mine)\b/i.test(line),line);
    assert(/[.?!]$/.test(line),line);
    water.add(read(243,r));
    return line;
  });
  assert.equal(new Set(lines).size,2048);
  assert.equal(api.digest(),h);
  assert.equal(read(4),cursor);
  return lines;
}
const original=collect();
assert.match(original[0],/bench/);
assert.match(original[512],/ladder/);
assert.match(original[544],/Eda/);
assert.match(original[576],/ferryman/);
assert.match(original[2047],/roofer/);
go(48000+2047);
const wet=collect(),high=read(242,2047);
assert.equal(read(243,2047),3);
assert.notEqual(original[2047],wet[2047]);
go(804);
const falling=collect();
assert(read(241,2047)<high);
assert.notEqual(wet[2047],falling[2047]);
for(let i=0;i<12&&read(241,2047);i++)go(805);
assert.equal(read(241,2047),0);
assert.equal(read(242,2047),high);
const dry=collect(),end=read(5),digest=api.digest();
assert.notEqual(wet[2047],dry[2047]);
assert.notEqual(original[2047],dry[2047]);
assert.equal(water.size,4);
assert.equal(api.recall(before),1);
for(let r=0;r<2048;r++)assert.equal(placeVoice(r),"");
assert.equal(api.recall(survey),1);
assert.deepEqual(collect(),original);
assert.equal(api.recall(end),1);
assert.deepEqual(collect(),dry);
assert.equal(api.digest(),digest);
const size=api.encode();
assert.equal(api.decode(size),1);
assert.deepEqual(collect(),dry);
console.log("Survey voice passed. All 2,048 names and notes, 64 district decks, four wet classes, high water, recall and replay.");
