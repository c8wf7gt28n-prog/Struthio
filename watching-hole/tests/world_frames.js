/* Render the complete address space from its actual state. */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto");
const g=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(g.memory.buffer),hashes=new Set(),unlabelled=new Set();
function load(name){
 const tape=fs.readFileSync("build/"+name+".whs");
 mem.set(tape,g.savebuf());assert(g.decode(tape.length));
}
function hash(r,angle){
 const ptr=g.view_place(r,angle);assert(ptr);
 unlabelled.add(crypto.createHash("sha256").update(mem.subarray(ptr+9500,ptr+48000)).digest("hex"));
 return crypto.createHash("sha256").update(mem.subarray(ptr,ptr+48000)).digest("hex");
}
assert(g.new_game());assert(!g.view_place(0,0));
load("The-Watershed");const turn=g.readout(4,0),h=g.digest();
for(let r=0;r<2048;r++)for(let b=0;b<4;b++)hashes.add(hash(r,b));
assert.equal(g.digest(),h);assert.equal(g.readout(4,0),turn);
assert.equal(hashes.size,8192);assert.equal(unlabelled.size,8192);
const tmp=fs.mkdtempSync("build/printed-");
try{
 const script=["import build/The-Watershed.whs"];
 for(const [n,r] of [[0,"B5-02"],[16,"R01-01"],[512,"N01-01"],[544,"N01-33"],[576,"N01-65"],[2047,"N16-96"]]){
  for(let c=0;c<4;c++)script.push("cut "+r+" "+c+" "+tmp+"/"+n+"-"+c+".pbm");
 }
 script.push("fast R01-01","803","803","gauge N01-33","cut N01-33 0 "+tmp+"/wet.pbm","export "+tmp+"/wet.whs");
 const out=require("node:child_process").execFileSync("build/watch",["--script"],{input:script.join("\n")+"\n",encoding:"utf8"});
 assert.match(out,/Depth 239 mm/);
 for(const n of [0,16,512,544,576,2047])for(let a=0;a<4;a++){
    const raster=fs.readFileSync(tmp+"/"+n+"-"+a+".pbm");
    assert.equal(crypto.createHash("sha256").update(raster.subarray(11)).digest("hex"),hash(n,a));
 }
 assert.deepEqual(fs.readFileSync(tmp+"/wet.whs"),fs.readFileSync("build/Water-in-the-Post.whs"));
 const wet=crypto.createHash("sha256").update(fs.readFileSync(tmp+"/wet.pbm").subarray(11)).digest("hex");
 load("Water-in-the-Post");assert.equal(wet,hash(544,0));load("The-Watershed");
 console.log("Native survey agrees with WebAssembly at six sites, four bearings, flood stage and exported tape.");
}finally{fs.rmSync(tmp,{force:true,recursive:true})}
assert(!g.view_place(2048,0)&&!g.view_place(0,4)&&!g.small_place(-1,0));
const before=hash(544,0);
load("Water-in-the-Post");const during=hash(544,0);
assert.notEqual(before,during);
const t=g.readout(4,0);assert(g.recall(turn));assert.equal(before,hash(544,0));assert(g.recall(t));assert.equal(during,hash(544,0));
assert(g.play(804));assert.notEqual(during,hash(544,0));
assert(g.recall(t));assert.equal(during,hash(544,0));
console.log(hashes.size,"different room and camera rasters. Before, during and after water, recall identical.");
