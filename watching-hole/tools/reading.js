/* An illustrated reading from one continuous playthrough. Run after make bank.
 * Every picture is a native game frame and all prose is read from the tape. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict"),{chromium}=require("playwright");
const read=f=>fs.readFileSync(f);
const game=new WebAssembly.Instance(new WebAssembly.Module(read("build/watch.wasm"))).exports;
const mem=new Uint8Array(game.memory.buffer),str=p=>Buffer.from(mem.slice(p,mem.indexOf(0,p))).toString();
const tape=read("build/The-Long-Way-Reading.whs");
mem.set(read("assets/ink.pak"),game.plates_buf());assert(game.new_game());
mem.set(tape,game.savebuf());assert.equal(game.decode(tape.length),1);
const pages=[
  ["The burnt corner",0,[0]],
  ["A piece of cloth",5,[5,6]],
  ["The moving archive",76,[71,76]],
  ["The observation theatre",99,[96,99]],
  ["The false exit",108,[108,112]],
  ["Back in my room",132,[132,133]],
  ["Make it rain",3912,[3912]],
  ["The night shift",3946,[3946]],
  ["For Eight",4326,[4326]],
  ["Four brass corners",5576,[5576],6],
  ["No callers",5578,[5578,5579],6],
  ["A woman on the step",5581,[5580,5581],6],
  ["Knock first",5582,[5582,5583],6],
  ["A time sheet",10603,[10601,10603],6],
  ["A bell of my own",10604,[10604,10605],5],
  ["Six minutes",136,[135,136]],
  ["A strip of paper",138,[137,138]],
  ["Two sugars",141,[141,142,143]],
  ["Under the door",144,[144,145]],
  ["One knock",146,[146,147]],
  ["Tea for two",149,[148,149]],
  ["The second address",150,[150,151]],
  ["Four bridges",152,[152,155]],
  ["The laundry",156,[156,167]],
  ["The cinema",175,[174,175]],
  ["Behind the dial",184,[180,184]],
  ["Eight",185,[185,186]],
  ["The letter",195,[187,191,195]],
  ["One passenger left",196,[196,197]],
  ["Chalk Quay",198,[198,199]],
  ["Whisper Vault",208,[208]],
  ["Terminal Nine",246,[246,247]],
  ["Ten",249,[249,250]],
  ["The ticket",251,[251]],
  ["Supper",252,[252]],
  ["A fourth ring",253,[253]],
  ["Room for four",254,[254]],
  ["Your side",255,[255]],
  ["The table",256,[256]],
  ["The next verse",259,[257,259]],
  ["A very small theft",262,[261,262]],
  ["The crossing",265,[264,265]],
  ["The other end",268,[267,268]],
  ["The empty chair",270,[269,270]],
  ["As far as I get",271,[271]],
  ["One knock",272,[272]],
  ["The fourth place",273,[273]],
  ["The burnt corner",274,[274]],
  ["Under the chimney",275,[275]]
];
const two=n=>String(n).padStart(2,"0");
const pretty=s=>s.replace(/(^|[\s(])'/g,"$1‘").replaceAll("'","’");
// Numbers in the supper chapter are relative to the short tour.
const turn=t=>t>=135&&t<=275?t+10471:t;
const records=pages.map(([title,raw,events,mode=0],i)=>{
  const frame=turn(raw),lines=events.map(turn);
  assert.equal(game.recall(frame),1);
  const addr=game.frame(mode),image=Buffer.from(mem.slice(addr,addr+48000)).toString("base64");
  const prose=lines.map(t=>{const s=str(game.turn_text(t));assert(s,s+" at "+t);return pretty(s)});
  const minute=game.readout(3),day=1+Math.floor(minute/1440);
  return {title,image,prose,num:two(i+1),time:'DAY '+two(day)+'    /    '+two(Math.floor(minute/60)%24)+':'+two(minute%60),
    step:lines[0]+(lines.length>1?"–"+lines.at(-1):"")};
});
const font=name=>read("assets/fonts/"+name+".ttf").toString("base64");
const eye=read("browser/shell.html").toString().match(/<symbol id="eye"[^>]*>(.+?)<\/symbol>/)[1];
const css=`
@page{size:420pt 632pt;margin:0}
@font-face{font-family:WhCaps;src:url(data:font/ttf;base64,${font("display")})}
@font-face{font-family:WhMono;src:url(data:font/ttf;base64,${font("mono")})}
*{box-sizing:border-box;margin:0}
body{background:#161713;color:#f6f0df;-webkit-print-color-adjust:exact;print-color-adjust:exact}
section{position:relative;break-after:page;width:420pt;height:632pt;padding:0 25pt}
section:last-of-type{break-after:auto}
header,footer,.kicker{display:flex;justify-content:space-between;align-items:center;font:9pt WhMono;letter-spacing:1.05pt}
header{height:54pt}
header strong{font:19pt WhCaps;letter-spacing:.6pt;display:flex;align-items:center;gap:7pt}
svg{stroke:#fa935c;stroke-width:2.5;fill:none;width:28pt;height:20pt}
svg circle{fill:#fa935c}header span,footer{color:#d3cbb8}
canvas{width:370pt;height:222pt;display:block;image-rendering:pixelated;outline:.6pt solid #4d4b41}
.kicker{margin:21pt 0 7pt;color:#fc9863}
.kicker i{height:.6pt;background:#575446;flex:1;margin:0 10pt}
h1{font:38pt/1.05 WhCaps;letter-spacing:.24pt;margin:0 0 13pt}
article{font:18pt/1.38 'Liberation Serif',serif}
p{margin-top:8pt;text-wrap:pretty}
footer{position:absolute;bottom:0;left:25pt;right:25pt;height:40pt;border-top:.7pt solid #645c4d;font-size:8.5pt;letter-spacing:.75pt}
footer b{display:flex;gap:1.5pt}
footer i{display:block;background:#605d4e;width:2pt;height:6pt}
footer i.on{background:#fa935c}
`;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const page=await browser.newPage({offline:true});
  await page.setContent('<!doctype html><meta charset="utf-8"><title>The Watching Hole · The Fourth Place</title><style>'+css+'</style><body></body>');
  const sizes=await page.evaluate(async({records,eye})=>{
    for(const [i,r] of records.entries()){
      const el=document.createElement("section");
      el.innerHTML='<header><strong><svg viewBox="0 0 52 32">'+eye+'</svg>THE WATCHING HOLE</strong><span>'+r.num+' / '+records.length+'</span></header><canvas width="800" height="480"></canvas><div class="kicker">'+r.time+'<i></i>TURN '+r.step+'</div><h1></h1><article></article><footer><span>THE FOURTH PLACE</span><b></b><span>09-K</span></footer>';
      el.querySelector('h1').textContent=r.title;
      for(const t of r.prose){const p=document.createElement("p");p.textContent=t;el.querySelector("article").append(p)}
      for(let n=0;n<records.length;n++){const mark=document.createElement('i');if(n<=i)mark.className="on";el.querySelector('footer b').append(mark)}
      const c=el.querySelector("canvas").getContext("2d"),buf=c.createImageData(800,480),s=atob(r.image);
      for(let j=0;j<800*480;j++){
        const ink=s.charCodeAt(j>>3)&(128>>(j&7)),p=4*j;
        buf.data[p]=ink?4:244;buf.data[p+1]=ink?5:240;buf.data[p+2]=ink?4:226;buf.data[p+3]=255;
      }
      c.putImageData(buf,0,0);document.body.append(el);
    }
    await document.fonts.ready;
    return [...document.querySelectorAll('section')].map((s,i)=>{
      const a=s.querySelector("article"),foot=s.querySelector("footer").getBoundingClientRect(),heading=s.querySelector("h1");
      let size=18;
      while(a.getBoundingClientRect().bottom>foot.top-15 && size>15){size-=.25;a.style.fontSize=size+'pt'}
      if(a.getBoundingClientRect().bottom>foot.top-10||heading.scrollWidth>heading.clientWidth+2)throw Error("Overflow on "+(i+1));
      return size;
    });
  },{records,eye});
  await page.pdf({path:"build/The-Fourth-Place.pdf",preferCSSPageSize:true,printBackground:true,tagged:true});
  console.log(records.length,"pages. Smallest text in story",Math.min(...sizes),"pt.");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
