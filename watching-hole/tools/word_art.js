// The notebook reuses one-bit scenes from the same C engine and save as the player.
'use strict';
const fs=require("node:fs"),z=require("node:zlib"),assert=require("node:assert/strict");
function u32(n){const b=Buffer.alloc(4);b.writeUInt32BE(n>>>0);return b}
function chunk(type,data){
  const block=Buffer.concat([Buffer.from(type),data]);
  let c=-1;
  for(const x of block){c^=x;for(let i=0;i<8;i++)c=(c&1)?(c>>>1)^0xedb88320:c>>>1;}
  return Buffer.concat([u32(data.length),block,u32(~c)]);
}
function png(pixels){
  // Two inks applied to the game's exact 800-pixel rows, compressed as tightly as zlib allows.
  const header=Buffer.concat([u32(800),u32(480),Buffer.from([1,3,0,0,0])]);
  const raw=Buffer.alloc(101*480);
  raw.forEach((_,i)=>{if(i%101!==0)raw[i]=pixels[i-Math.floor(i/101)-1]});
  return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),chunk('IHDR',header),
    chunk('PLTE',Buffer.from('f3eddc1f211d','hex')),chunk('IDAT',z.deflateSync(raw,{level:9,memLevel:9})),chunk('IEND',Buffer.alloc(0))]).toString("base64");
}
module.exports=function illustrations(wasm,book,masters=[]){
  const game=new WebAssembly.Instance(wasm).exports, mem=new Uint8Array(game.memory.buffer);
  const plates=fs.readFileSync("assets/ink.pak"),tour=fs.readFileSync("extras/panel-bank/tour.whs");
  mem.set(plates,game.plates_buf());assert.equal(game.new_game(),1);
  const keys=new Map(),pictures=[];
  function register(name,buf){
    if(!keys.has(name)){keys.set(name,pictures.length);pictures.push(png(buf))}
    return keys.get(name);
  }
  const plate=n=>{
    const page=plates.subarray(48000*n,48000*(n+1));
    assert.equal(page.length,48000,"Missing word plate "+n);
    const slot=register('plate'+n,page);
    masters[slot]=n;
    return slot;
  };
  // A deck print is independent of the reference tour. Render it at the door
  // before any tickets have been taken or any letters recovered.
  const prints=new Set();
  for(let n=0;n<48;n++){
    const key='n'+String(n+1).padStart(2,'0'),ptr=game.frame(100+n);
    const view=mem.subarray(ptr,ptr+48000);
    assert.equal(view.length,48000,key);
    assert(view.some(b=>b!==255)&&view.some(b=>b!==0),"Blank night print "+key);
    const art=register(key,view);
    book.places[key].art=art;prints.add(pictures[art]);
  }
  assert.equal(prints.size,48,"Each night deck needs its own illustration");
  mem.set(tour,game.savebuf());assert.equal(game.decode(tour.length),1);
  const id=r=>r<16?'r'+String(r).padStart(2,'0'):'d'+String(1+Math.floor((r-16)/31)).padStart(2,'0');
  const byArea=new Map();
  for(let t=0;t<=game.readout(5,0);t++){
    const area=id(game.readout(21,t));
    if(!byArea.has(area))byArea.set(area,t);
  }
  // Keep original plate numbers as stable IDs for the same angle across
  // several moments. The compact picture index is specific to this build.
  const moments=new Set();
  for(const v of Object.values(book.views)){
    v.art=plate(Number(v.id));
    moments.add(pictures[v.art]);
  }
  assert.equal(moments.size,40,"Every comparison needs a distinct illustration");
  for(const [key,p] of Object.entries(book.places)){
    if(key[0]==="n"||key[0]==="l")continue;
    if(p.plates){p.art=book.views[p.art].art;continue}
    if("eaft".includes(key[0])){p.art=plate(p.art);continue}
    if(key==='r00'){p.art=plate(1);continue}
    const t=byArea.get(key);
    assert.ok(t!==undefined&&game.recall(t)===1,key);
    assert.equal(id(game.readout(0,0)),key);
    const ptr=game.frame(0);
    p.art=register(key,mem.subarray(ptr,ptr+48000));
  }
  // Use the actual three construction stages for thread, bell and answer.
  const sample=fs.readFileSync("extras/panel-bank/Night-Bell.whs");
  mem.set(sample,game.savebuf());assert.equal(game.decode(sample.length),1);
  for(const [key,t] of [["e01",1],["e02",5],["e03",6]]){
    assert.equal(game.recall(t),1);
    assert.equal(game.readout(13,0),Math.min(5,t));
    const ptr=game.frame(5);
    book.places[key].art=register(key,mem.subarray(ptr,ptr+48000));
  }
  return pictures;
};
