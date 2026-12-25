// Replays recordings through the JavaScript rules and checks their chains.
// usage: node replay.mjs <dir> name...
import fs from 'node:fs';
const A='/home/user/Struthio/.claude/worktrees/wf_f380b2f0-f8c-6/arcade/';
const R=(await import(A+'src/data/rules.mjs')).default;
const {Game}=await import(A+'src/sim/game.mjs');
const KIND=[null,'LEFT','RIGHT','STRAIGHT'];
const [dir,...names]=process.argv.slice(2);
for(const name of names){
 const frames=fs.readFileSync(`${dir}/${name}.frames`);
 const lines=fs.readFileSync(`${dir}/${name}.chain`,'utf8').trim().split('\n');
 const seed=Number(lines[0].split(' ')[1]),shielded=lines[1].split(' ')[1]==='1';
 const g=new Game(R,{seed});g.start();const s=g.state;const ev={};let li=2,ok=true;
 for(let t=0;t<frames.length;t++){
  const b=frames[t];
  if(shielded){if(s.sim.lives<3)s.sim.lives=3;if(s.player.invulnerableTicks<2)s.player.invulnerableTicks=2;}
  const flap=!!(b&4);
  const i={left:!!(b&1),right:!!(b&2),flapEdge:flap,flapKind:flap?KIND[(b>>3)&3]:null,chordEdge:!!(b&32),dartEdge:!!(b&64),dartSide:(b&64)?((b&128)?'RIGHT':'LEFT'):null};
  const r=g.tick(i);for(const e of r.events)ev[e.type+(e.kind&&e.type==='SCORE_AWARD'?':'+e.kind:'')+(e.cause?':'+e.cause:'')]=(ev[e.type+(e.kind&&e.type==='SCORE_AWARD'?':'+e.kind:'')+(e.cause?':'+e.cause:'')]||0)+1;
  if((t+1)%600===0){if(lines[li++]!==g.chain)ok=false;}
 }
 if(lines[li]!==g.chain)ok=false;
 console.log(name,frames.length,ok?'chain ok':'CHAIN MISMATCH',JSON.stringify(ev));
}
