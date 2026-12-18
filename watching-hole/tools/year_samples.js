/* Replay the same uncut story used by the player. No state injection. */
const fs=require("fs");
module.exports=g=>{
  const ram=new Uint8Array(g.memory.buffer),tape=fs.readFileSync("build/The-Other-Chair.whs");
  const read=k=>g.readout(k,0);
  function save(name){
    const size=g.encode();
    if(size<12)throw Error("Cannot save "+name);
    fs.writeFileSync("build/"+name+".whs",Buffer.from(ram.slice(g.savebuf(),g.savebuf()+size)));
    console.log(name,read(432),"days",read(438),"doors",read(439),"places",read(433),"glass plates",read(441),"meetings",read(440),"revisions",read(442),"returns mask",read(6),"events");
  }
  function go(c){if(g.play(c)!==1)throw Error("Long Years at "+read(432)+" cmd "+c)}
  ram.set(tape,g.savebuf());if(g.decode(tape.length)!==1)throw Error("The Other Chair");
  go(890);save("The-Long-Years");
  for(let q=0;q<16;q++){
    const day=365*(q>>2)+[91,182,274,365][q%4]+(q===15);
    while(read(432)<day)go(1024+1440*Math.min(30,day-read(432)));
    if(read(433)!==q+1)throw Error("Lost a season");
    if(!q)save("First-Spring");
    if([0,2,3,5,8,9,12,14].includes(q))go(896+q);
  }
  save("Four-Years");
};
