// The same six stages seen after a long absence and with the player
// returning at exactly the hour of each knot. Check all four perspectives.
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),crypto=require('node:crypto');
const g=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.env.CHIME_WASM||'build/watch.wasm'))).exports;
const mem=new Uint8Array(g.memory.buffer),tape=fs.readFileSync('extras/panel-bank/Two-Keys.whs');
const paper=fs.readFileSync('assets/ink.pak'),angles=[0,1,2,3],bytes=800*480/8;
mem.set(paper,g.plates_buf());
const read=(k,r=0)=>g.readout(k,r),e=(i,k)=>g.episode(i,k);
const go=c=>assert.equal(g.play(c),1,'Command '+c);
function start(){
  assert(g.new_game());mem.set(tape,g.savebuf());assert(g.decode(tape.length));
  go(712);go(752);
}
function image(p){
  assert(p,'Missing cutaway');
  return crypto.createHash('sha256').update(mem.subarray(p,p+bytes)).digest('hex');
}
start();
const before=read(4);
go(1024+7*1440);
const after=read(4),site=read(190),digest=g.digest(),stages=[];
assert(site>=0&&site<512);assert.equal(read(191),6);
for(let i=0;i<read(181);i++){
  if(e(i,4)!==6)continue;
  const stage=stages.length+1;
  assert.equal(e(i,3),site);assert.equal(e(i,19),site);
  assert.equal(e(i,17),stage);assert.equal(e(i,18),stage);
  const views=angles.map(a=>image(g.life_frame(i,a)));
  const p=g.life_frame(i,4),offset=e(i,29)*bytes;
  assert(p&&offset>0);
  assert(Buffer.from(mem.subarray(p,p+bytes)).equals(paper.subarray(offset,offset+bytes)));
  stages.push({i,stage,views});
}
assert.equal(stages.length,6);
assert.equal(new Set(stages.flatMap(s=>s.views)).size,24);
assert.equal(g.digest(),digest);
assert(g.decode(g.encode()));
assert(g.recall(before));assert.equal(read(190),-1);assert.equal(read(191),0);
for(const {i} of stages)assert.equal(g.life_frame(i,0),0,'A future chime leaked into the past');
assert(g.recall(after));
for(const {i,views} of [...stages].reverse()){
  assert.deepEqual(angles.map(a=>image(g.life_frame(i,a))),views);
}
assert.equal(g.digest(),digest);
let visits=0;
for(const {i,stage,views} of stages){
  start();go(1024+60*(i+1));
  assert.equal(read(191),stage);assert(read(192,site)>visits);visits=read(192,site);
  assert.equal(read(193,site),6);
  assert.deepEqual(angles.map(a=>image(g.section_frame(site,a))),views,'Wrong room at stage '+stage);
}
console.log('Chime images match at six return times in four views, before and after reload and rewind.');
