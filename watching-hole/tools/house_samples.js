/* Generate every workshop start from real actions in the released engine. */
"use strict";
const fs=require("fs"),vm=require("vm");
module.exports=function(game,home,atlas){
  const mem=new Uint8Array(game.memory.buffer),read=(k,i=0)=>game.readout(k,i);
  const graph=atlas.rooms.map(()=>[]);
  for(const e of atlas.edges)if(["DOOR","LIFT","LADDER","CRAWL"].includes(e.kind)&&e.open)graph[e.from].push(e.to);
  const plan=vm.runInNewContext(fs.readFileSync("browser/key_plan.js","utf8")+"\n;buildKeyPlan")(game,graph);
  const act=c=>{if(game.play(c)!==1)throw Error("House key failed "+c)};
  mem.set(home,game.savebuf());if(!game.decode(home.length))throw Error("Opening");
  function sample(name){
    const n=game.encode(),b=Buffer.from(mem.slice(game.savebuf(),game.savebuf()+n));
    if(b[3]!==15||!game.decode(n))throw Error("Workshop journal "+name);
    fs.writeFileSync("build/"+name+".whs",b);
  }
  act(840);sample("The-House-Key");
  const first=read(4),min=plan.next(read(344),read(0)).left;
  let last=-1;
  while(read(341)<8){
    const {command,walk,left}=plan.next(read(344),read(0));
    if(left!==min+first-read(4)||left<1)throw Error("No descending path");
    if(command===853)sample("Before-the-Cut");
    if(command>=872)walk.forEach(act);else act(command);
    if(read(4)===last)throw Error("No movement");last=read(4);
  }
  if(read(4)-first!==min||read(342,1)!==0)throw Error("Fitted key");
  sample("The-Parcel-Lift");
  console.log("House Key",min,"commands,",plan.states.length,"arrangements,",plan.edges,"transitions,",plan.unreachable,"traps.");
};
