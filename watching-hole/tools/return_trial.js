// Two real tenth decisions with no clock, weather or location difference.
// Requires the native edition's WebAssembly module and ImageMagick.
'use strict';
const fs=require('node:fs'),assert=require('node:assert/strict'),{execFileSync}=require('node:child_process');
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('build/watch.wasm'))).exports;
const mem=new Uint8Array(api.memory.buffer),tmp=fs.mkdtempSync("build/returns-");
mem.set(fs.readFileSync('assets/ink.pak'),api.plates_buf());api.new_game();
const paper='#f2eede',warm='#ffa06e',quiet='#c3bfaf',night='#131510',stroke='#50544a';
const a=['-size','1700x1160','xc:'+night,'-colorspace','sRGB','-type','TrueColor'];
const label=(x,y,text,size=30,font='mono',ink=paper)=>a.push('-font','assets/fonts/'+font+'.ttf','-fill',ink,'-pointsize',String(size),'-annotate','+'+x+'+'+y,text);
const rect=(x,y,w,h,c)=>a.push('-fill',c,'-draw','rectangle '+x+','+y+' '+(x+w-1)+','+(y+h-1));
function branch(name){
  const data=fs.readFileSync('build/'+name+'.whs');mem.set(data,api.savebuf());assert(api.decode(data.length));
  const p=api.life_frame(9,4);assert(p);
  const file=tmp+'/'+name+'.pbm';fs.writeFileSync(file,Buffer.concat([Buffer.from('P4\n800 480\n'),Buffer.from(mem.slice(p,p+48000))]));
  const e=Array.from({length:74},(_,k)=>api.episode(9,k));
  return {file,e};
}
try{
  const A=branch('Hourly-Returns'),B=branch('One-Long-Absence');
  for(const k of [1,2,23,27,50,51,52])assert.equal(A.e[k],B.e[k]);
  assert(A.e[2]===265&&A.e[5]===0&&B.e[5]===265&&B.e[17]===4);
  label(42,56,'THE WATCHING HOLE     /     KASANDRA     +     AETHELGARD',25,'mono',warm);
  label(1368,56,'R09-02    /    10',25,'mono',warm);
  label(40,162,'Nine hours in the same maze',103,'display');
  label(42,218,'Both journeys reach Brass Market with the same energy. Only your visits differ.',36,'body');
  for(const [i,{file,e}] of [A,B].entries()){
    const x=42+i*816;
    rect(x,260,800,2,stroke);
    label(x,315,i?'One nine-hour absence':'Nine hourly returns',40,'bold');
    label(x,367,'Chance of your return in the next hour',27,'mono',quiet);
    label(x+713,367,e[24]+'%%',32,'mono',warm);
    rect(x,392,800,8,stroke);rect(x,392,8*e[24],8,warm);
    a.push('(',file,'-colorspace','sRGB','-type','TrueColor','-fill',paper,'-opaque','white','-fill','#070804','-opaque','black',')','-geometry','+'+x+'+423','-composite');
    label(x,977,i?'She ties the keys.':'She sets out for home.',54,'bold');
    label(x,1041,i?'TIE THE KEYS':'HEAD HOME',30,'mono',warm);label(x+733,1041,String(e[9]),32,'mono',warm);
    rect(x,1060,800,1,stroke);
    label(x,1106,i?'HEAD HOME':'TIE THE KEYS',30,'mono',quiet);label(x+733,1106,String(e[10]),32,'mono',quiet);
  }
  execFileSync('magick',[...a,'-strip','PNG8:build/Nine-Hours.png']);
}finally{fs.rmSync(tmp,{recursive:true,force:true})}
