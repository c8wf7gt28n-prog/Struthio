// All shipped starts must still decode and restore the present after a rewind.
const fs=require('node:fs'),assert=require('node:assert/strict');
const game=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('build/watch.wasm'))).exports;
const mem=new Uint8Array(game.memory.buffer);
assert(game.new_game());
const starts=fs.readdirSync('extras/panel-bank').filter(n=>n.endsWith('.whs'));
for(const name of starts){
  const tape=fs.readFileSync('extras/panel-bank/'+name);
  mem.set(tape,game.savebuf());assert.equal(game.decode(tape.length),1,name);
  const t=game.readout(5,0),h=game.digest();
  assert(game.recall(0));assert.equal(game.readout(120,0),0);assert(game.recall(t));
  assert.equal(game.digest(),h,name);
  if(tape[3]>=4)assert.equal(tape.readUInt32LE(8),h>>>0);
  const n=game.encode();assert.equal(game.decode(n),1);assert.equal(game.digest(),h,name);
}
console.log(starts.length,'sample tapes loaded, recalled and exported.');
