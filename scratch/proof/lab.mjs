// The JavaScript rules as an oracle: start a run, meddle with its state, fly it, and write
// cases the Rust probe can replay.
import fs from 'node:fs';
export const A='/home/user/Struthio/.claude/worktrees/wf_f380b2f0-f8c-6/arcade/';
export const R=(await import(A+'src/data/rules.mjs')).default;
export const {Game}=await import(A+'src/sim/game.mjs');
export const T=await import(A+'src/sim/tower.mjs');
const {digest}=await import(A+'src/core/canonical.mjs');
const KIND=[null,'LEFT','RIGHT','STRAIGHT'];
const KIND_BITS={LEFT:1,RIGHT:2,STRAIGHT:3};
export function canonical(v){
 if(v===null)return'null';if(v===true)return'true';if(v===false)return'false';
 if(typeof v==='number'){if(!Number.isSafeInteger(v))throw new Error('noninteger '+v);return String(v);}
 if(typeof v==='string')return JSON.stringify(v);
 if(Array.isArray(v))return'['+v.map(canonical).join(',')+']';
 return'{'+Object.keys(v).sort().map((k)=>JSON.stringify(k)+':'+canonical(v[k])).join(',')+'}';
}
export function inputOf(b){
 const flap=!!(b&4);
 return{left:!!(b&1),right:!!(b&2),flapEdge:flap,flapKind:flap?KIND[(b>>3)&3]:null,chordEdge:!!(b&32),dartEdge:!!(b&64),dartSide:(b&64)?((b&128)?'RIGHT':'LEFT'):null};
}
export function byteOf(i){
 return(i.left?1:0)|(i.right?2:0)|(i.flapEdge?4:0)|((KIND_BITS[i.flapKind]||0)<<3)|(i.chordEdge?32:0)|(i.dartEdge?64:0)|(i.dartSide==='RIGHT'?128:0);
}
// input shorthands
export const I={none:0,left:1,right:2,flap:4,flapLeft:4|8,flapRight:4|16,flapUp:4|24,chord:4|24|32,dartLeft:64,dartRight:64|128};
export function fresh(seed=1){const g=new Game(R,{seed});g.start();return g;}
export function rival(over={}){
 return{id:1,kind:'RIVAL',class:'HUNTER',ghost:'BLINKY',tier:1,lifecycle:'MOUNTED',x:120*256,y:100*256,vx:0,vy:0,facing:-1,phase:0,timer:0,rngDraws:0,joustAwarded:false,...over};
}
// Flies `frames` (bytes) from the game's present state; returns the case line and what happened.
export function fly(id,g,frames){
 const start=canonical(g.state);
 if(digest(g.state)!==g.stateDigest())throw new Error('canonical mismatch');
 const digests=[],events=[];let error=null;
 for(const b of frames){
  try{const r=g.tick(inputOf(b));digests.push(r.digest);events.push(r.events);}catch(e){error=String(e);break;}
 }
 return{line:[id,Buffer.from(frames.slice(0,digests.length)).toString('hex'),start,digests.join(',')].join('\t'),events,error,state:g.state};
}
export function names(events){const n={};for(const tick of events)for(const e of tick){const k=e.type+(e.type==='SCORE_AWARD'?':'+e.kind:'')+(e.cause?':'+e.cause:'');n[k]=(n[k]||0)+1;}return n;}
export function repeat(n,b){return Array(n).fill(b);}
export function write(file,lines){fs.writeFileSync(file,lines.join('\n')+'\n');}
