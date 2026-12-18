/* Second model of the workshop, with explicit object addresses, separate
 * wax and brass histories and no reuse of the C predicates. Check even the
 * invalid arrangements. Verify every Dijkstra price by Bellman equality. */
"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),vm=require("node:vm");
const g=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const {rooms,edges}=require("../build/atlas.json"),adj=rooms.map(()=>[]);
for(const e of edges)if(e.open&&["DOOR","LIFT","CRAWL","LADDER"].includes(e.kind))adj[e.from].push(e.to);
const plan=vm.runInNewContext(fs.readFileSync("browser/key_plan.js","utf8")+"\n;buildKeyPlan")(g,adj);
const travel=[[0,4,4,1],[4,0,2,3],[4,2,0,3],[1,3,3,0]];
const unpack=v=>[v%5,Math.floor(v/5)%5,Math.floor(v/25)%5,Math.floor(v/125)%5];
function model(v,s,cmd){
 const pick=unpack(v),phase=Math.floor(v/625),hands=pick.filter(i=>i===4).length;
 if(hands>2||(phase===8&&pick[1]!==0))return -1;
 const used=pick.map(x=>x===s||x===4);
 const pack=p=>pick.reduceRight((n,x)=>5*n+x,p);
 if(cmd<849){
  const j=(cmd-841)%4;
  if(phase===8&&j===1)return -1;
  if(cmd<845){
   if(hands===2||pick[j]!==s)return -1;
   pick[j]=4;
  }else{
   if(pick[j]!==4)return -1;
   pick[j]=s;
  }
  return pack(phase);
 }
 const recipes=[
  [1,[0],{0:1,3:4}],[0,[0],{1:2,4:5}],[1,[1],{0:3,1:4,2:5}],
  [2,[0,1,3],{5:6}],[3,[1,2],{6:7}],[0,[1],{7:8}]
 ];
 const [site,ingredients,changes]=recipes[cmd-849];
 if(s!==site||!ingredients.every(j=>used[j])||changes[phase]===undefined)return -1;
 if(cmd===854)pick[1]=0;
 return pack(changes[phase]);
}
const visited=new Set([4*66]);
let checked=0,moves=0;
for(let v=0;v<5625;v++)for(let s=0;s<4;s++)for(let c=841;c<=854;c++){
 const observed=g.key_try(v,s,c),expect=model(v,s,c);
 if(observed!==expect)throw Error("Custody mismatch "+[v,s,c,observed,expect]);
 checked++;
}
for(const n of visited){
 const s=n%4,v=n>>2,add=(b,c,w)=>{
   visited.add(b);moves++;
   assert(plan.price[n]<=plan.price[b]+w);
   if(plan.action[n]===c)assert.equal(plan.price[n],plan.price[b]+w);
 };
 for(let c=841;c<=854;c++){
  const v2=model(v,s,c);
  if(v2>=0)add(v2*4+s,c,1);
 }
 for(let t=0;t<4;t++)if(t!==s)add(v*4+t,872+t,travel[s][t]);
 if(v<5000){
   assert(plan.price[n]>0&&plan.price[n]<65535);
   const step=plan.next(v,plan.sites[s]),c=step.command;
   assert.equal(step.left,plan.price[n]);
   if(c>=872){
    const dest=c-872;
    assert.equal(step.walk.length,travel[s][dest]);
    assert.equal(step.left,step.walk.length+plan.price[v*4+dest]);
   }else{
    assert(c>840&&c<=854);const v2=model(v,s,c);
    assert(v2>=0);assert.equal(step.left,1+plan.price[v2*4+s]);
   }
 }else assert.equal(plan.price[n],0);
}
assert.equal(visited.size,plan.states.length);assert.equal(moves,plan.edges);
assert(plan.states.every(s=>visited.has(s)));assert.equal(plan.unreachable,0);assert.equal(plan.price[264],30);
for(let r=0;r<2048;r++){
 const a=plan.next(66,r);assert(a.left>0&&a.left<65535);
 const p=[r,...a.walk];
 for(let j=1;j<p.length;j++)assert(adj[p[j-1]].includes(p[j]));
 assert(plan.sites.includes(p.at(-1)));
}
for(const args of [[-1,0,844],[0,-1,845],[66,0,855],[66,0,840],[66,4,843],[5625,0,841]])assert.equal(g.key_try(...args),-1);
console.log("House Key proof.",checked,"rules,",moves,"transitions,",visited.size,"reachable arrangements,",plan.terminals,"finished, no trap. Start price",plan.price[264],"commands. Route from all 2048 rooms.");
