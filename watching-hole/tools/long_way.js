/* Continue the full tour. Replay only public commands. Recover the slip
 * rhythm from this history and leave on the same tide as the solo sailing. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
module.exports=function longWay(wasm){
 const g=new WebAssembly.Instance(wasm).exports;
 const mem=new Uint8Array(g.memory.buffer),read=k=>g.readout(k,0);
 const run=c=>assert.equal(g.play(c),1,"Long way rejected "+c+" at "+read(5));
 const input=n=>fs.readFileSync("extras/panel-bank/"+n+".whs");
 function load(b){mem.set(b,g.savebuf());assert.equal(g.decode(b.length),1)}
 function tape(){const n=g.encode();return Buffer.from(mem.slice(g.savebuf(),g.savebuf()+n))}
 assert(g.new_game());
 const route=input("Supper");
 load(route);
 const start=Array.from({length:read(5)},(_,i)=>g.readout(20,i+1)).indexOf(570);
 assert.equal(start,134);assert(g.recall(start));
 const phase=read(3)%30;
 load(input("Grand-Tour"));
 assert.equal(read(40),16);assert.equal(read(11),48);assert.equal(read(46),1);
 assert.equal(read(5),10603);
 const extra=(phase+30-(read(3)+1)%30)%30;
 run(1024+480+extra);run(522);
 assert.equal(read(15),1);
 for(let t=start+1;t<=route.readUInt32LE(4);t++){
   const c=route.readUInt16LE(10+t*2);
   if(c>=573&&c<=575)run(572+Number(String(read(53))[read(52)]));
   else run(c);
 }
 assert.equal(read(67),11);
 assert.equal(read(5),10723);
 const invitation=tape();load(invitation);
 fs.writeFileSync("build/The-Long-Way.whs",invitation);
 for(const c of [645,646,647,648])run(c);
 for(let i=0;i<4;i++){
   run(649+i);
   const seat=[0,1,2,3].find(j=>g.readout(84,j)===i);
   if(!i)run(653+(seat^1));
   run(653+seat);assert.equal(read(81),5);run(648);
 }
 for(const c of [657,657,658,660,661,521])run(c);
 assert.equal(read(85),288);
 const ending=tape();load(ending);
 fs.writeFileSync("build/The-Long-Way-Reading.whs",ending);
 console.log("The Long Way",read(5),"turns, 48 plates, 16 letters, lock, bell, chair, key, ferry, supper and rain.");
 return invitation.toString("base64");
};
