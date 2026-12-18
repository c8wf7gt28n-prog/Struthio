// A live replay must rebuild views from state, even if the future had fruit.
"use strict";
const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const game=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('build/watch.wasm'))).exports;
const mem=new Uint8Array(game.memory.buffer),tape=fs.readFileSync('extras/panel-bank/Two-Keys.whs');
const read=(k,r=0)=>game.readout(k,r);
const go=c=>{assert.equal(game.play(c),1,"Command "+c+" at "+read(4));};
const start=()=>{assert(game.new_game());mem.set(tape,game.savebuf());assert(game.decode(tape.length));};
function views(r){
  const digest=game.digest(),out=[];
  for(let v=0;v<4;v++){
    const p=game.section_frame(r,v);assert(p,'Room '+r);
    out.push(crypto.createHash('sha256').update(mem.subarray(p+9500,p+48000)).digest('hex'));
    assert.equal(game.digest(),digest);
  }
  assert.equal(new Set(out).size,4);
  return out;
}
function confirm(sequence){
  const n=game.encode(),end=read(5);
  assert(game.decode(n));
  for(const [t,r,frame] of sequence.reverse()){
    assert(game.recall(t));
    assert.deepEqual(views(r),frame,'Restoration failed on turn '+t);
  }
  assert(game.recall(end));
  assert.equal(new Set(sequence.flatMap(a=>a[2])).size,sequence.length*4);
}
start();
const visit=[];
for(const c of [0,712,740,741,742,743,744,746,748]){
  if(c)go(c);
  if(c===744){
    assert(read(154));
    for(let a=0;a<4;a++){
      assert.equal(game.section_frame(0,a),0);
      assert.equal(game.window_frame(0,a),0);
      assert.equal(game.small_section_frame(0,a),0);
    }
  }else visit.push([read(4),0,views(0)]);
}
confirm(visit);
start();
const orchard=[],stages=new Set();
function record(){
  const stage=read(129,140);
  stages.add(stage);
  orchard.push([read(4),140,views(140)]);
}
for(const c of [712,2,4,140,722,723,717,715,724,734]){
  go(c);
  if(c>=722||c===140||c===717||c===715)record();
}
for(let n=0;n<256&&!game.allowed(726);n++){
  go(game.allowed(725)?725:713);
  if(!stages.has(read(129,140)))record();
}
assert.equal(read(133,140),1);record();
go(726);assert.equal(read(137,140),1);record();
go(728);assert.equal(read(129,140),3);record();
assert.equal(stages.size,5);
confirm(orchard);
console.log("Rebuilt "+(visit.length+orchard.length)*4+" cutaways after tape reload and reverse seek, including all five soil states, harvest, pruning and tea. Private turns block cutaways.");
