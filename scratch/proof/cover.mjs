// Lists the parts of the rules that a coverage run never executed.
// usage: node cover.mjs <coverage dir> [file filter...]
import fs from 'node:fs';
const [dir,...want]=process.argv.slice(2);
const files=want.length?want:['sim/step.mjs','sim/ai.mjs','sim/physics.mjs','sim/world.mjs','sim/tower.mjs','sim/state.mjs','sim/game.mjs','core/fixed.mjs','core/rng.mjs'];
const merged=new Map(); // url -> Map(rangeKey -> count)
for(const f of fs.readdirSync(dir)){
 const j=JSON.parse(fs.readFileSync(`${dir}/${f}`,'utf8'));
 for(const sc of j.result){
  if(!files.some((w)=>sc.url.endsWith(w)))continue;
  let m=merged.get(sc.url);if(!m){m=new Map();merged.set(sc.url,m);}
  for(const fn of sc.functions)for(const r of fn.ranges){const k=`${r.startOffset}:${r.endOffset}:${fn.functionName}`;m.set(k,(m.get(k)||0)+r.count);}
 }
}
for(const [url,m] of [...merged].sort()){
 const path=url.replace('file://','');const src=fs.readFileSync(path,'utf8');
 const lineOf=(o)=>src.slice(0,o).split('\n').length;
 console.log(`\n=== ${path.split('/arcade/')[1]} ===`);
 const un=[...m].filter(([,c])=>c===0).map(([k])=>k.split(':')).map(([a,b,n])=>({a:+a,b:+b,n})).sort((x,y)=>x.a-y.a||y.b-x.b);
 // drop ranges nested inside another uncovered range
 const top=[];for(const r of un){if(top.some((t)=>t.a<=r.a&&t.b>=r.b))continue;top.push(r);}
 for(const r of top){const text=src.slice(r.a,r.b).replace(/\n/g,'⏎');console.log(`L${lineOf(r.a)} [${r.n||'(top)'}] ${text.length>150?text.slice(0,150)+'…':text}`);}
 if(!top.length)console.log('(everything ran)');
}
