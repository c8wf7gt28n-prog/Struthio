// Verifies the finished WASM rendering, excluding the identifier and compass.
"use strict";
const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const a=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('build/watch.wasm'))).exports;
const mem=new Uint8Array(a.memory.buffer),tape=fs.readFileSync('extras/panel-bank/tour.whs');
assert(a.new_game());mem.set(tape,a.savebuf());assert(a.decode(tape.length));
const before=a.digest(),seen=new Set(),all=new Set(),hash=b=>crypto.createHash('sha256').update(b).digest('hex');
for(let r=0;r<512;r++)for(let v=0;v<4;v++){
 const p=a.section_frame(r,v);assert(p,'not visited '+r);
 const pixels=mem.subarray(p,p+48000);
 all.add(hash(pixels));
 const stripped=pixels.subarray(9500);
 assert(stripped.some(x=>x!==255)&&stripped.some(x=>x!==0));
 seen.add(hash(stripped));
}
assert.equal(a.digest(),before);assert.equal(all.size,2048);assert.equal(seen.size,2048);
for(const [r,c] of [[-1,0],[512,0],[7,-1],[0,4]])assert.equal(a.section_frame(r,c),0);
assert(a.recall(0));assert.equal(a.section_frame(511,0),0);assert.equal(a.window_frame(4,0),0);
assert(a.recall(a.readout(5,0)));assert.equal(a.digest(),before);
console.log("512 addresses × 4 angles. All 2048 cutaways differ even with the top 95 rows removed.");
