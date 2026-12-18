// Edit and repack any of the 345 native one-bit masters. Standalone and offline.
// Also accepts binary PBM files with comments in the header.
'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const shape=Buffer.from("P4\n800 480\n"),len=48000,count=345;
const out='assets/ink.pak',dir=process.argv[3]||'build/masters';
const job=process.argv[2]||'check';
const name=i=>path.join(dir,String(i).padStart(3,"0")+'.pbm');
const existing=fs.existsSync(out)?fs.readFileSync(out):null;
if(job==='unpack'){
  assert(existing && existing.length===len*count);
  fs.mkdirSync(dir,{recursive:true});
  for(let i=0;i<count;i++)if(fs.existsSync(name(i)))throw Error('Existing image '+name(i));
  for(let i=0;i<count;i++)fs.writeFileSync(name(i),Buffer.concat([shape,existing.subarray(i*len,i*len+len)]),{flag:'wx'});
  console.log(count,'binary PBM masters in',dir);
}else if(job==='pack'){
  const plates=Array.from({length:count},(_,i)=>{
    const buf=fs.readFileSync(name(i));
    const header=buf.subarray(0,-len).toString('ascii').replace(/#[^\n]*/g,'');
    assert.match(header,/^P4\s+800\s+480\s+$/,name(i));
    return buf.subarray(-len);
  });
  const output=Buffer.concat(plates);
  assert.equal(output.length,count*len);
  if(existing && existing.equals(output))console.log('Exact match. No changes.');
  else {
    if(existing)fs.writeFileSync(out+'.bak',existing,{flag:'wx'});
    fs.writeFileSync(out+'.new',output,{flag:'wx'});fs.renameSync(out+'.new',out);
    console.log('Wrote',out);
  }
}else if(job==='check'){
  assert(existing && existing.length===len*count);
  const keys=new Set();
  for(let i=0;i<count;i++){
    const p=existing.subarray(i*len,(i+1)*len);
    assert.ok(p.some(x=>x!==0)&&p.some(x=>x!==255),'Blank master '+i);
    keys.add(require('node:crypto').createHash('sha256').update(p).digest('hex'));
  }
  assert.equal(keys.size,count);
  console.log(count,'distinct masters,',existing.length,'bytes');
}else throw Error('Use check, unpack or pack.');
