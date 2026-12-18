// Reproduce every word from the command tape, without artefacts of how far
// a reader has already travelled in the book.
'use strict';
const fs=require('node:fs'),assert=require('node:assert/strict'),vm=require('node:vm');
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('build/watch.wasm'))).exports;
const tape=fs.readFileSync('extras/panel-bank/Two-Keys.whs'),mem=new Uint8Array(api.memory.buffer);
const {mouseLetter,mouseLine,mouseTitle}=vm.runInNewContext(
  fs.readFileSync('browser/letters.js','utf8')+'\n;({mouseLetter,mouseLine,mouseTitle})',{api});
const go=c=>assert.equal(api.play(c),1,'step '+c);
const collect=i=>[mouseLetter(i).question,mouseLetter(i).answer,mouseTitle(i),mouseLine(i)];
const questions=new Set(),quiet=new Set(),stars=new Set();
let count=0;
for(const mode of [0,1,2,3]){
  mem.set(tape,api.savebuf());assert(api.decode(tape.length));
  go(712);go(752);go(761);
  if(mode===1)go(764);
  if(mode===2)go(771);
  if(mode===3){go(1084);go(763)}
  for(let m=0;m<4;m++)go(45664);
  const n=api.readout(181,0),end=api.readout(5,0),digest=api.digest(),pages=[];
  let prior=null;
  assert(n>=2976);
  for(let i=0;i<n;i++){
    const e=k=>api.episode(i,k),record=collect(i),[q,a,t,l]=record;
    assert(q&&t&&l);assert(!/undefined|NaN|[:;]/.test(record.join(' ')));
    assert.equal(!!a,e(86)>=0);
    if(!(e(78)&1)){
      assert.equal(q,prior[0]);
      if(prior[1])assert.equal(a,prior[1]);
    }
    if(e(78)&16)questions.add(q);
    if(e(76)===3&&!(e(78)&(16|128)))quiet.add(t);
    if(e(78)&32)stars.add(t);
    pages.push(record);prior=record;count++;
  }
  assert.equal(api.digest(),digest);
  assert(api.recall(0));assert.deepEqual(collect(0),["","","",""]);
  assert(api.recall(end-1));
  const visible=api.readout(181,0);
  assert(visible<n&&visible>0);
  assert.deepEqual(collect(visible),["","","",""]);
  for(let i=0;i<visible;i+=17)assert.deepEqual(collect(i),pages[i]);
  assert(api.recall(end));assert.equal(api.digest(),digest);
  const size=api.encode();assert(api.decode(size));
  for(let i=n-1;i>=0;i--)assert.deepEqual(collect(i),pages[i]);
}
assert(questions.size>=64);assert(quiet.size>=24);assert.equal(stars.size,16);
console.log('Tin letters:',count,'pages,',questions.size,'delivered questions, 16 stars, recall and re-export passed.');
