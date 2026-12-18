/* Evaluate the same letter in the book, in the Press's minimal context and
 * on a canvas. Never let a print, return or flood rewrite an older page. */
"use strict";
const fs=require("node:fs"),vm=require("node:vm"),assert=require("node:assert/strict");
const {chromium}=require("playwright");
const get=name=>fs.readFileSync(name);
const g=new WebAssembly.Instance(new WebAssembly.Module(get("build/watch.wasm"))).exports;
const {rooms,districts}=JSON.parse(get("build/atlas.json"));
const source=String(get("browser/place_voice.js"))+"\n"+get("browser/year_cards.js");
const buf=new Uint8Array(g.memory.buffer);
function load(file){
  const tape=get("build/"+file+".whs");buf.set(tape,g.savebuf());assert.equal(g.decode(tape.length),1);
}
const read=(k,r=0)=>g.readout(k,r);
let cap=0,last=-1;
const roomRead=(k,r=0)=>{
  if(k===430||k===433)return read(k,r);
  assert.equal(k,435);assert(r>=0&&r<=cap,"later card read");
  return read(k,r);
};
const visibleStep=(i,k)=>{assert(i>=0&&i<=last,"later watch read");return g.year_step(i,k)};
const {yrLetter,placeName}=vm.runInNewContext(source+"\n({yrLetter,placeName})",
  {rooms,districts,read:roomRead,api:{year_step:visibleStep}});
function card(q){
  cap=q;last=read(435,q);
  const lines=Array.from(yrLetter(q,last));
  assert.equal(lines.length,4);assert.equal(lines.at(-1),"Kas");
  assert(lines.join(" ").includes(placeName(g.year_step(last,2))));
  for(const s of lines)assert(!/undefined|null|NaN|  |\s[.,!?]/.test(s),s);
  return lines;
}
(async()=>{
  load("First-Spring");
  const first=card(0);assert.equal(yrLetter(1,last).length,0);
  assert.equal(yrLetter(0,last-1).length,0);assert.equal(yrLetter(-1,last).length,0);
  assert.equal(g.play(896),1);
  assert.deepEqual(card(0),first);
  load("Four-Years");
  const h=g.digest(),n=read(431),book=Array.from({length:16},(_,q)=>card(q));
  assert.deepEqual(book[0],first);
  for(let q=15;q>=0;q--)assert.deepEqual(card(q),book[q]);
  assert.equal(g.digest(),h);
  const words=book.reduce((sum,c)=>sum+c.slice(0,-1).join(" ").split(/\s+/).length,0);
  assert(words>=1000);
  const watches=Array.from({length:n},(_,i)=>Array.from({length:21},(_,k)=>g.year_step(i,k)));
  const addresses=book.map((_,q)=>read(435,q));
  // Replay the genuine drawing code. Only the photo and download target
  // are stubbed. Check ink size, baseline, signature and overflow on every
  // plate. The middle line must respond to a change of the earlier marks.
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const p=await browser.newPage({offline:true});
    await p.evaluate(({rooms,districts,watches,addresses})=>{
      window.rooms=rooms;window.districts=districts;
      window.$=id=>document.getElementById(id);
      window.pad=n=>String(n).padStart(2,"0");
      window.time=t=>pad(Math.floor(t/60)%24)+":"+pad(t%60);
      window.make=(t,c,s)=>Object.assign(document.createElement(t),{className:c||"",textContent:s||""});
      window.button=(s,fn,c)=>Object.assign(make("button",c,s),{onclick:fn});
      window.api={year_step:(i,k)=>watches[i][k],frame:()=>{},year_frame:()=>0};
      window.activeMode=0;
      window.read=(k,q)=>k===435?addresses[q]:({430:1,431:5844,432:1461,433:16,434:0})[k]||0;
      window.watches=watches;
    },{rooms,districts,watches,addresses});
    await p.addScriptTag({content:source});
    const result=await p.evaluate(()=>{
      const box=make("div");document.body.append(box);
      let lowest=100,min=99,largest=0,signs=0;
      HTMLAnchorElement.prototype.click=function(){};
      const write=CanvasRenderingContext2D.prototype.fillText;
      CanvasRenderingContext2D.prototype.fillText=function(s,x,y,m){
        if(this.canvas.width===1600&&x===952&&y>=280&&y!==725){
          min=Math.min(min,parseFloat(this.font));
          largest=Math.max(largest,this.measureText(s).width);
          lowest=Math.min(lowest,685-y);
        }
        if(y===725&&s==="Kas")signs++;
        return write.call(this,s,x,y,m);
      };
      const originals=[],alt=[];
      for(const all of [originals,alt]){
        if(all===alt)for(const watch of watches)watch[16]=0;
        for(let q=0;q<16;q++){
          yrCards(box,q,()=>{},()=>{},false);
          all.push([...box.querySelectorAll(".ycScript p")].map(p=>p.textContent));
          $("ycPNG").onclick();
        }
      }
      return {originals,alt,signs,lowest,min,largest};
    });
    assert.equal(result.signs,32);assert.deepEqual(result.originals,book);
    assert(result.lowest>=0&&result.min>=18&&result.largest<578,JSON.stringify([result.min,result.lowest,result.largest]));
    assert.deepEqual(result.alt[0],book[0]);
    const revised=result.alt.filter((page,q)=>page.join()!==book[q].join()).length;
    assert(revised>=3);
    console.log("Glass post passed.",words,"words before signatures,",revised,"mark-dependent sample letters, 32 exports, smallest ink",result.min+"px. No future reads.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
