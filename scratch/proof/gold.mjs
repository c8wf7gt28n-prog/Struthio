import fs from 'node:fs';
const A='/home/user/Struthio/.claude/worktrees/wf_f380b2f0-f8c-6/arcade/';const OUT='/tmp/claude-0/s/975223776811/scratchpad/work/proof/out/';
const R=(await import(A+'src/data/rules.mjs')).default;
const {Game}=await import(A+'src/sim/game.mjs');
const T=await import(A+'src/sim/tower.mjs');
// the soak test's own bot
const src=fs.readFileSync(A+'tests/tower-sim.mjs','utf8');
const body=src.slice(src.indexOf('function makeBot'),src.indexOf('// RULES checked'));
const makeBot=new Function('SUB','frame',body+';return makeBot;')(256,(o={})=>({left:false,right:false,flapEdge:false,...o}));
const KIND={LEFT:1,RIGHT:2,STRAIGHT:3};
function fuzz(seed){let r=seed,left=0,right=0,n=0;const rnd=()=>((r=(Math.imul(r,1103515245)+12345)>>>0)/4294967296);
 return()=>{if(--n<=0){n=5+rnd()*50|0;const d=rnd()*3|0;left=d===0;right=d===1;}
 const flap=rnd()<.12,dart=rnd()<.012,k=rnd()*4|0;
 return{left:!!left,right:!!right,flapEdge:flap,flapKind:flap?[null,'LEFT','RIGHT','STRAIGHT'][k]:null,chordEdge:flap&&k===3&&rnd()<.6,dartEdge:dart,dartSide:dart?(rnd()<.5?'LEFT':'RIGHT'):null};};}
function run(name,{seed,shielded,rounds,max,input}){
 const g=new Game(R,{seed});g.start();const s=g.state,f=[],chain=[],each=[],ev={};
 for(let t=0;t<max;t++){
  if(shielded){if(s.sim.lives<3)s.sim.lives=3;if(s.player.invulnerableTicks<2)s.player.invulnerableTicks=2;}
  const i=input(s,T.towerContent(s));
  f.push((i.left?1:0)|(i.right?2:0)|(i.flapEdge?4:0)|((KIND[i.flapKind]||0)<<3)|(i.chordEdge?32:0)|(i.dartEdge?64:0)|(i.dartSide==='RIGHT'?128:0));
  const r=g.tick(i);each.push(g.tickDigest);for(const e of r.events)ev[e.type]=(ev[e.type]||0)+1;
  if(f.length%600===0)chain.push(g.chain);
  if(s.sim.shell==='GAMEOVER'||s.tower.round>rounds)break;
 }
 chain.push(g.chain);
 fs.writeFileSync(OUT+`${name}.frames`,Buffer.from(f));
 fs.writeFileSync(OUT+`${name}.chain`,`seed ${seed}\nshielded ${shielded?1:0}\n`+chain.join('\n')+'\n');
 fs.writeFileSync(OUT+`${name}.each`,each.join('\n'));
 console.log(name,f.length,'round',s.tower.round,'score',s.sim.score,JSON.stringify(ev));
}
run('climb',{seed:11,shielded:true,rounds:11,max:3e5,input:makeBot(11*31+1)});
run('mortal',{seed:77,shielded:false,rounds:99,max:2e5,input:makeBot(77*31+1)});
run('wild',{seed:2024,shielded:true,rounds:99,max:60000,input:fuzz(2024)});
run('wild_mortal',{seed:5,shielded:false,rounds:99,max:60000,input:fuzz(99)});
