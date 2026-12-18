/* Walk the whole orchard in one playthrough. This fixture exercises all 16
   growing beds with the actual atlas, including an extended absence. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
module.exports=function orchard(game){
  const mem=new Uint8Array(game.memory.buffer);
  const seed=fs.readFileSync("build/Salt-Orchard.whs");
  mem.set(seed,game.savebuf());assert.equal(game.decode(seed.length),1);
  const read=(k,n=0)=>game.readout(k,n);
  const act=c=>assert.equal(game.play(c),1,"step "+c+" in "+read(0)+" at "+read(4));
  const use=c=>{if(game.allowed(c))act(c)};
  const graph=JSON.parse(fs.readFileSync('build/atlas.json')).edges.filter(e=>e.open&&e.to<512&&e.from<512&&['DOOR','LADDER','LIFT','CRAWL'].includes(e.kind));
  function walk(dest){
    const list=[[read(0)]],seen=new Set([read(0)]);
    for(const p of list){
      const a=p.at(-1);
      if(a===dest){p.slice(1).forEach(act);use(729);return}
      for(const e of graph)if(e.from===a&&!seen.has(e.to)){seen.add(e.to);list.push([...p,e.to])}
    }
    throw Error("No route");
  }
  const plots=[];
  function plant(r){
    walk(r);act(723);plots.push(r);
    use(720);use(735);act(717);act(715);act(724);use(734);act(721);
  }
  act(722);plant(140);
  for(let i=0;i<16&&!game.allowed(726);i++){use(725);act(715)}
  act(726);act(728);walk(0);
  if(read(150)===2)act(742);
  if(!read(152))act(740);
  act(727);act(742);act(743);act(744);act(746);act(748);act(751);
  for(const d of [0,8,3,9,10,1,2,5,11,15,14,6,7,12,13])
    plant(d%3?16+d*31+(7*d+2)%31:d);
  walk(0);act(1024+2880);
  assert.equal(read(143),16);
  for(const r of plots)assert.equal(read(133,r),1,"Expected a pear at "+r);
  const n=game.encode(),old=game.digest();assert.equal(game.decode(n),1);assert.equal(old,game.digest());
  fs.writeFileSync('build/Sixteen-Trees.whs',Buffer.from(mem.slice(game.savebuf(),game.savebuf()+game.encode())));
  console.log('Sixteen Trees',read(5),'turns, 16 living beds and 16 ripe pears');
};
