// Exercise both cameras at the instant of an exchange, on earlier visits,
// and after a tape has been rebuilt. Read the actual emitted one-bit frames.
'use strict';
const fs=require('fs'),assert=require('node:assert/strict'),crypto=require('crypto');
const g=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('build/watch.wasm'))).exports;
const m=new Uint8Array(g.memory.buffer),key=fs.readFileSync('extras/panel-bank/Two-Keys.whs');
const R=(k,r=0)=>g.readout(k,r),E=(i,k)=>g.episode(i,k),go=c=>assert.equal(g.play(c),1,'command '+c);
const bearings=[0,1,2,3],ink=fs.readFileSync('assets/ink.pak'),size=48000;
m.set(ink,g.plates_buf());
function load(){
  assert(g.new_game());m.set(key,g.savebuf());assert(g.decode(key.length));go(712);go(752);
}
function print(p){
  assert(p,'Missing room');
  return crypto.createHash('sha256').update(m.subarray(p,p+size)).digest('hex');
}
const now=r=>bearings.map(a=>print(g.section_frame(r,a)));
const then=i=>bearings.map(a=>print(g.mouse_frame(i,a)));
load();
const door=R(4),bare=now(0);
go(761);
const drum=now(0);for(const a of bearings)assert.notEqual(bare[a],drum[a]);
go(45664);
const end=R(4),digest=g.digest(),samples=new Map();
let projection=0,answers=0,waiting=0,passed=0;
for(let i=0;i<R(181);i++){
  const mask=E(i,78),room=E(i,75);
  if(mask&32)projection++;
  else if(mask&8){if(answers++>3)continue;}
  else if(E(i,76)===1){if(waiting++>1)continue;}
  else if(mask&2){if(passed++>3)continue;}
  else continue;
  const views=then(i);
  assert.equal(new Set(views).size,4);
  if(mask&32)assert.equal(room,0);
  if(mask&8){assert.equal(E(i,4),10);assert.equal(E(i,3),room);}
  if(room===E(i,3))assert.deepEqual(bearings.map(a=>print(g.life_frame(i,a))),views);
  samples.set(i,{room,views,mask});
}
assert.equal(projection,16);
assert(answers>=16&&waiting&&passed);
assert.equal(g.digest(),digest);
assert(g.decode(g.encode()));
assert(g.recall(door));
assert.deepEqual(now(0),bare);assert.equal(g.mouse_frame(0,0),0);
assert(g.recall(end));
for(const [i,{views}] of [...samples].reverse())assert.deepEqual(then(i),views);
assert.equal(g.digest(),digest);
assert.equal(g.mouse_frame(0,4),0);assert.equal(g.mouse_frame(-1,0),0);
for(const [i,{views,room,mask}] of samples){
  load();go(761);go(1024+60*(i+1));
  assert.equal(R(202),room);
  if(mask&8)assert.equal(R(215,room),1);
  assert.deepEqual(now(room),views,'Mouse replay mismatch at hour '+(i+1));
}
console.log('Tin mouse ink passed. All 16 star additions and '+samples.size*4+' views match live, rewind and reload.');
