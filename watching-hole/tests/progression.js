// Independent, finite reachability proofs for the two manual object puzzles.
// One action costs one command. A walk counts once per door. This is a
// projection, not a proof about all campaign states. Optional camera changes,
// real-time absences, unrelated chapters and storage limits are outside it.
// Model edges are constructed from puzzle requirements before loading WASM.
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const {edges}=require("../build/atlas.json");
const seq=(lo,hi)=>Array.from({length:hi-lo+1},(_,j)=>lo+j);
const has=(n,i)=>!!(n&(1<<i));

function solve(name,start,finished,moves,invariant){
  const ids=new Map(),nodes=[],goals=[];
  let arcs=0;
  function find(s,from,cmd){
    const key=JSON.stringify(s);
    if(ids.has(key))return ids.get(key);
    invariant(s);
    const n={s,from,cmd,depth:from?from.depth+1:0,ways:from?0n:1n,
             out:new Map(),incoming:[],remaining:-1};
    ids.set(key,n);nodes.push(n);return n;
  }
  const root=find(start);
  // Breadth-first discovery. Keep distinct command edges, even when two
  // switches lead to the same progress state.
  for(const n of nodes){
    if(finished(n.s)){goals.push(n);continue}
    moves(n.s,(cmd,edits={})=>{
      assert(!n.out.has(cmd));
      const t=find({...n.s,...edits},n,cmd);
      n.out.set(cmd,t);t.incoming.push(n);arcs++;
      if(t.depth===n.depth+1)t.ways+=n.ways;
    });
  }
  assert(goals.length);
  // Reverse flood from every valid ending. Each nonterminal must have a
  // successor of strictly lower rank, including after an incorrect action.
  const reverse=goals.slice();
  for(const n of goals)n.remaining=0;
  for(const n of reverse)for(const p of n.incoming)if(p.remaining<0){
    p.remaining=n.remaining+1;reverse.push(p);
  }
  assert.equal(reverse.length,nodes.length,name+" has unreachable endings from some states");
  const closer=n=>[...n.out].find(([,t])=>t.remaining===n.remaining-1);
  for(const n of nodes)if(n.remaining)assert(closer(n));
  const count=goals.filter(n=>n.depth===root.remaining).reduce((sum,n)=>sum+n.ways,0n);
  console.log(name+" — "+nodes.length+" states, "+arcs+" directed actions, no traps, "+
    root.remaining+" commands minimum, "+count+" shortest command sequences.");
  return {root,goals,nodes,closer,count};
}

// Water progresses through dry, flooded, tagged and cleared. A part has
// three states: at source, carried, installed. Reading any exit plate earns
// the same right to return. Intrusion is saturated at the two-hour threshold.
const door=Array.from({length:16},()=>[]);
for(const e of edges)if(e.from<16&&e.to<16&&e.open&&["DOOR","CRAWL","LIFT","LADDER"].includes(e.kind))
  door[e.from].push(e.to);
const opening=solve("Warm Wall to reopened shutter",
  {r:0,water:0,fuse:0,signal:0,lens:0,file:0,photo:0,exit:0,risk:0,choice:0,wait:0},
  s=>s.choice&&!s.wait,
  (s,add)=>{
    if(s.wait){add(534,{wait:s.wait-1});return}
    if(!s.r&&s.exit===2){
      add(532,{choice:1,wait:s.risk===10?2:1});
      add(533,{choice:2,wait:2,risk:10});return;
    }
    for(const r of door[s.r]){
      const pair=[s.r,r].sort((a,b)=>a-b).join("/");
      if(pair==="11/15"&&s.fuse!==2)continue;
      if(pair==="6/14"&&s.lens!==2)continue;
      add(r,{r});
    }
    add(522,{signal:s.r===3?1:s.signal});
    add(534,!s.r&&(s.water===1||s.water===2)?{r:8}:{});
    switch(s.r){
      case 0:if(s.water===1)add(531,{water:2});break;
      case 1:if(!s.water){
        for(const c of [523,524,525])add(c,{risk:Math.min(10,s.risk+1)});
        add(526,{water:1});
      }break;
      case 5:if(!s.file)add(531,{file:1});break;
      case 6:if(s.file&&s.signal&&s.lens===1)add(531,{lens:2});break;
      case 7:if(s.exit<2){
        for(const c of seq(536,540))add(c,{exit:1});
        if(s.exit)add(542,{exit:2});
      }break;
      case 9:if(!s.fuse)add(531,{fuse:1});break;
      case 10:if(s.water===2){
        for(const c of [527,528,530])add(c);
        add(529,{water:3});
      }break;
      case 12:if(!s.photo)add(531,{photo:1});break;
      case 13:if(!s.lens)add(531,{lens:1});break;
      case 15:if(s.water===3&&s.fuse===1)add(531,{fuse:2});break;
    }
  },s=>{
    if(s.fuse===2)assert.equal(s.water,3);
    if(s.lens||s.file||s.photo||[5,6,7,11,12,13,14].includes(s.r))assert.equal(s.fuse,2);
    if(s.lens===2)assert(s.file&&s.signal);
    if(s.exit||[7,14].includes(s.r))assert.equal(s.lens,2);
    if(s.choice)assert(!s.r&&s.exit===2);
  });

// Each object has exactly one physical location: its home wing, her coat
// (0), or its destination machine. An installed part never returns to stock.
const target=[3,4,2,1],ran=(s,i)=>has(s.running,i);
const bridges=solve("Four bridges to open clock",
  {at:0,loc:[1,2,3,4],running:0,trail:"",bells:0},
  s=>s.bells===4,
  (s,add)=>{
    if(!s.at){
      if(s.running===15){
        for(const k of seq(1,4))add(597+k,{bells:+s.trail[3-s.bells]===k?s.bells+1:0});
      }else for(const k of seq(1,4))add(586+k,{at:k,trail:s.trail.includes(k)?s.trail:s.trail+k});
      return;
    }
    add(597,{at:0});
    const wing=s.at-1,part=target.indexOf(s.at);
    const relocate=(cmd,i,dest)=>{const loc=s.loc.slice();loc[i]=dest;add(cmd,{loc})};
    if(s.loc[wing]===s.at)relocate(591,wing,0);
    else if(s.loc[part]!==s.at){
      s.loc.forEach((p,i)=>{if(!p)relocate(592+i,i,i===part?s.at:0)});
    }else if(!ran(s,wing))add(596,{running:s.running|(1<<wing)});
  },s=>{
    assert.equal(new Set(s.trail).size,s.trail.length);
    if(s.at)assert(s.trail.includes(s.at));
    for(const [i,p] of s.loc.entries()){
      assert(p===0||p===i+1||p===target[i]);
      if(p!==i+1)assert(s.trail.includes(i+1));
      if(p===target[i])assert(s.trail.includes(p)&&s.loc[p-1]!==p);
      if(ran(s,target[i]-1))assert.equal(p,target[i]);
    }
    if(s.bells)assert(!s.at&&s.running===15);
  });
assert.equal(bridges.goals.length,24);
assert.equal(new Set(bridges.goals.map(n=>n.s.trail)).size,24);
const histogram={};
// Independent lower bound. The four required tools form one permutation
// cycle. A wing entered before the supplier of its tool costs a second
// round trip. Otherwise the player can pick up, fit and run in one visit.
// Twenty-four base actions = four each of enter, take, fit, run, leave,
// strike. Compare the analytic bound to the graph for every ticket.
for(const {depth,s} of bridges.goals){
  const early=target.filter((dest,i)=>s.trail.indexOf(dest)<s.trail.indexOf(i+1)).length;
  assert.equal(depth,24+2*early,"nonminimal visit count for "+s.trail);
  histogram[depth]=(histogram[depth]||0)+1;
}
console.log("First crossing orders by minimum bridge commands",histogram);
assert.deepEqual(histogram,{26:4,28:16,30:4});
assert.equal(opening.root.remaining,37);
assert.equal(opening.count,60n);
assert.equal(bridges.count,4n);

// Differential witnesses. All entries here play real commands. No writes to
// a game object or to the world layout. Use a clean manual prefix for the
// machine puzzle, including solving Six Minutes from the on-screen rhythm.
const wasm=process.argv[2]||"build/watch.wasm";
const g=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(wasm))).exports;
const read=(k,r=0)=>g.readout(k,r);
const openingCommands=[...seq(0,16),...seq(522,534),...seq(536,544),570,583,587,645,707,712,802,806,46080];
const bridgeCommands=[...seq(583,608),645];
let played=0,rejected=0,checked=0,loaded=0;
function play(c){
  assert.equal(g.play(c),1,"legal command "+c+" from turn "+read(4));
  played++;
}
function deny(c){
  const pos=read(4),end=read(5),hash=g.digest();
  assert.equal(g.allowed(c),0);assert.equal(g.play(c),0);
  assert.equal(read(4),pos);assert.equal(read(5),end);assert.equal(g.digest(),hash);
  rejected++;
}
function inspect(graph,n){
  const s=n.s;
  if(graph===opening){
    assert.equal(read(0),s.r);
    const flags=read(2);
    const expect=[s.water>0,s.water>=2,s.water===3,s.fuse>0,s.fuse===2,!!s.signal,
      s.lens>0,!!s.file,s.lens===2,s.exit>0,s.exit===2,!!s.wait,!!s.choice&&!s.wait,
      s.choice===2,false,!!s.photo];
    for(const [i,b] of expect.entries())assert.equal(has(flags,i),b,"opening bit "+i);
    assert.equal(Math.min(10,read(10)),s.risk);
    for(const r of [0,2,4])assert.equal(read(32,r),s.water===1||s.water===2?80:0);
  }else{
    const expected=s.bells===4?6:s.running===15&&!s.at?5:4;
    assert.equal(read(57),expected);
    assert.equal(read(58),s.at);assert.equal(read(61),Number(s.trail));
    assert.equal(read(62),s.bells%4);assert.equal(read(64),s.running);
    for(const [i,p] of s.loc.entries()){
      const taken=has(read(59),i),fitted=has(read(60),target[i]-1);
      assert.equal(taken,p!==i+1);assert.equal(fitted,p===target[i]);
      assert.equal(taken&&!fitted,p===0);
    }
  }
}
function legal(graph,n){
  inspect(graph,n);
  if(!n.remaining)return;
  for(const c of graph===opening?openingCommands:bridgeCommands){
    assert.equal(!!g.allowed(c),n.out.has(c),"legality mismatch at "+read(4)+" for "+c);
    checked++;
  }
}
function shortestTo(n){
  const path=[];
  while(n.from){path.push(n.cmd);n=n.from}
  return path.reverse();
}
const prefix=shortestTo(opening.goals.find(n=>n.depth===opening.root.remaining));
function begin(graph){
  assert.equal(g.new_game(),1);
  if(graph===bridges){
    prefix.forEach(play);play(570);play(571);play(1030);play(572);
    for(const digit of String(read(53)))play(572+Number(digit));
    for(const c of seq(576,586))play(c);
  }
}
function roundtrip(graph,n,command){
  const pos=read(4),hash=g.digest(),size=g.encode();
  assert.equal(size,16+2*pos);
  assert.equal(g.recall(pos-1),1);
  deny(command);
  assert.equal(g.decode(size),1);
  assert.equal(read(4),pos);assert.equal(g.digest(),hash);
  inspect(graph,n);loaded++;
}
function witness(graph,through,extend=[],reload=false){
  begin(graph);
  let n=graph.root;
  function step(c){
    legal(graph,n);
    assert(n.out.has(c),"the model must accept "+c);
    play(c);n=n.out.get(c);
  }
  shortestTo(through).forEach(step);
  assert(n===through);legal(graph,n);
  if(through.remaining){
    const list=graph===opening?openingCommands:bridgeCommands;
    const denied=list.filter(c=>!n.out.has(c));
    deny(denied[(read(4)+n.remaining)%denied.length]);
    if(reload&&n.from)roundtrip(graph,n,graph.closer(n)[0]);
  }
  extend.forEach(step);
  while(n.remaining)step(graph.closer(n)[0]);
  inspect(graph,n);
  if(reload)roundtrip(graph,n,graph===opening?570:602);
}
// Every terminal outcome and an evenly spaced deterministic sample of
// intermediate states get real witnesses. Depth ties keep BFS insertion order.
for(const graph of [opening,bridges]){
  for(const end of graph.goals)witness(graph,end);
  for(let i=0;i<40;i++)witness(graph,graph.nodes[Math.floor(i*graph.nodes.length/40)],[],i%11===0);
}
// Demonstrate that entering a correct part in a wrong slot leaves it
// recoverable, and that a wrong fourth note only clears the dial prefix.
for(const i of seq(0,3)){
  const n=bridges.nodes.find(n=>n.s.at===i+1&&n.s.loc.every(p=>!p));
  witness(bridges,n,[592+i],true);
}
for(const goal of bridges.goals){
  const n=goal.from;
  assert.equal(n.s.bells,3);
  const wrong=598+Number(n.s.trail[0])%4;
  assert.equal(n.out.get(wrong).s.bells,0);
  witness(bridges,n,[wrong]);
}
console.log("WASM witnesses — "+played+" legal actions, "+checked+" permission checks, "+
  rejected+" rejected attempts with unchanged state, "+loaded+" replay round trips.");
