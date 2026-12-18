// Probe: what do the Warm Wall window captions (commands 696-699) say in the
// shipped WebAssembly build? Replays the parity tour and prints every line()
// produced by 696-699, with the plate base the engine reports (readout 108).
'use strict';
const fs=require('node:fs'),{execFileSync}=require('node:child_process');
const dir=process.argv[2];
const g=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(dir+'/build/watch.wasm'))).exports;
const U=()=>new Uint8Array(g.memory.buffer);
U().set(fs.readFileSync(dir+'/assets/ink.pak'),g.plates_buf());
const text=p=>{const u=U();let e=p;while(u[e])e++;return Buffer.from(u.subarray(p,e)).toString('utf8')};
const rows=execFileSync(dir+'/build/compare',['--trace'],{cwd:dir,encoding:'utf8'}).trim().split('\n').map(r=>JSON.parse(r));
g.new_game();
for(let t=1;t<rows.length;t++){
  const cmd=rows[t][0];
  if(g.play(cmd)!==1)throw Error('play '+cmd);
  if(cmd>=696&&cmd<=699)console.log('turn',t,'room',g.readout(0,0),'cmd',cmd,'plate base',g.readout(108,g.readout(0,0)),'->',JSON.stringify(text(g.line())));
}
