// Shows how Rust and JavaScript differ at the first differing tick of a case.
// usage: node explain.mjs <cases file> <id>
import fs from 'node:fs';
import {execFileSync} from 'node:child_process';
import {R,Game,inputOf,canonical} from './lab.mjs';
const [file,id]=process.argv.slice(2);
const line=fs.readFileSync(file,'utf8').split('\n').find((l)=>l.startsWith(id+'\t'));
const [,hex,start]=line.split('\t');
const out=execFileSync('./probe/target/release/probe',[file,id],{encoding:'utf8',maxBuffer:1<<28});
const m=out.match(/differs at tick (\d+)/);if(!m){console.log(out);process.exit(0);}
const tick=Number(m[1]);
const rustState=JSON.parse(out.split('\n').find((l)=>l.startsWith('STATE ')).slice(6));
const rustEvents=out.split('\n').find((l)=>l.startsWith('EVENTS ')).slice(7);
const g=new Game(R,{state:JSON.parse(start)});
const frames=Buffer.from(hex,'hex');let r;
for(let t=0;t<=tick;t++)r=g.tick(inputOf(frames[t]));
const flat=(v,p,o)=>{if(v!==null&&typeof v==='object'){for(const k of Object.keys(v))flat(v[k],p?p+'.'+k:k,o);}else o[p]=v;return o;};
const a=flat(JSON.parse(canonical(g.state)),'',{}),b=flat(rustState,'',{});
console.log(`${id}: first difference at tick ${tick} (input byte ${frames[tick]})`);
for(const k of new Set([...Object.keys(a),...Object.keys(b)]))if(a[k]!==b[k])console.log(`  ${k}: js ${a[k]}  rust ${b[k]}`);
console.log('  js events  ',JSON.stringify(r.events.map((e)=>{const {serial,...x}=e;return x;})));
console.log('  rust events',rustEvents);
