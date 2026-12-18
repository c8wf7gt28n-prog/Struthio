const fs=require("node:fs"),assert=require("node:assert/strict"),vm=require("node:vm");
const game=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(game.memory.buffer),{rooms,districts}=require("../build/atlas.json");
const {watchNotes,placeName}=vm.runInNewContext(["place_voice","watch_notes"].map(n=>fs.readFileSync("browser/"+n+".js","utf8")).join("\n")+"\n;({watchNotes,placeName})",{rooms,districts});
function load(name){
 const tape=fs.readFileSync("build/"+name+".whs");mem.set(tape,game.savebuf());assert.equal(game.decode(tape.length),1);
}
load("Four-Years");
const digest=game.digest();let limit=0;
const get=(i,k)=>{assert.ok(i<=limit);return game.year_step(i,k)};
const voice=watchNotes(get,placeName);
const rows=[];let repeats=0;
for(let i=0;i<5844;i++){
 limit=i;const s=voice(i);assert.ok(s.length>20&&s.length<245,s);assert.ok(!/undefined|NaN|\bnull\b|  |\b1 days|one doors/.test(s),s);
 if(rows.slice(-12).includes(s))repeats++;
 rows.push(s);
}
assert.equal(game.digest(),digest);
assert.equal(voice(-1),"");assert.equal(voice(5844),"");
const reverse=watchNotes(get,placeName);
for(let i=5843;i>=0;i--)assert.equal(reverse(i),rows[i]);
const unique=new Set(rows).size;
console.log("Four years:",unique,"distinct watch passages;",repeats,"exact repeats within 12 stops.");
assert.ok(unique>2000&&repeats<15);
if(process.env.TAKE_NOTES)fs.writeFileSync("build/daybook.txt",rows.join("\n"));
load("First-Spring");
limit=363;assert.equal(voice(363),rows[363]);assert.equal(watchNotes(get,placeName)(363),rows[363]);
limit=364;assert.equal(voice(364),"");assert.equal(watchNotes(get,placeName)(364),"");
console.log("Same text on rewind and shorter tape. No reads beyond the requested watch.");
