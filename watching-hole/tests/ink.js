
/* A distinct address plate or top-right seal cannot win this check.
 * Compare the lower 355 rows of the playable 800x480 picture. */
'use strict';
const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const folder=process.argv[2]||'build/panel-bank';
const source=JSON.parse(fs.readFileSync(folder+'/frames.json'));
const fd=fs.openSync(folder+'/frames.bin','r');
assert.equal(fs.fstatSync(fd).size,source.bytes);
const hash=b=>crypto.createHash('sha256').update(b).digest('hex');
const ids=new Set(),combined=new Set();
const groups=[['inner',r=>r.id<16&&r.state==='home',51],
              ['streets',r=>r.id>=16&&r.id<512&&r.state==='intact',992],
              ['night',r=>r.id>=512&&r.state==='night',4608]];
for(const [name,which,count] of groups){
 const full=new Set(),small=new Set(),bottom=new Set(),shots=source.records.filter(which);
 for(const r of shots){
  ids.add(r.id);
  for(const [size,seen] of [['full',full],['small',small]]){
   const item=r[size],buf=Buffer.alloc(item.length);
   assert.equal(fs.readSync(fd,buf,0,buf.length,item.offset),buf.length);
   assert.equal(hash(buf),item.sha256);
   seen.add(item.sha256);
   if(size==='full'){bottom.add(hash(buf.subarray(12500)));combined.add(item.sha256)}
  }
 }
 console.log(name,shots.length,'frames',full.size,'distinct at 800,',small.size,'at 416,',bottom.size,'at 800 without top 125 rows');
 assert.equal(shots.length,count);
 assert.equal(full.size,count);
 assert.equal(small.size,count);
 assert.equal(bottom.size,count);
}
assert.equal(ids.size,2048);assert.equal(combined.size,5651);
console.log('Checked',combined.size,'full camera outputs at',ids.size,'addresses');
fs.closeSync(fd)
