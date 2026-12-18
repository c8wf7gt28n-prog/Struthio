// Unmodified full-size shots from the 344-hour walk.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFileSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const bank=JSON.parse(fs.readFileSync('build/panel-bank/frames.json'));
const out='build/Her-Path.gif';
const stops=[1,3,4,6,7,8,9,10,11,12,14,15,16,17,21,27,28,185,200,230,241];
const beats=bank.records.filter(r=>r.save==="Her-Path.whs"&&(r.state.endsWith("_story")||
  r.state.endsWith("_ne")&&stops.includes(+r.state.split("_")[1]))).map(r=>[r.state,r.state.endsWith("_story")?165:86]);
const fd=fs.openSync('build/panel-bank/frames.bin','r');
const seen=new Set(),args=[];
const base=fs.mkdtempSync("build/reel-");
let turn=-1;
try{
  if(fs.fstatSync(fd).size!==bank.bytes)throw Error('Incomplete frame bank');
  for(const [beat,delay=125] of beats){
    const r=bank.records.find(row=>row.state===beat);
    if(!r || r.save!=='Her-Path.whs' || r.turn<turn || seen.has(r.full.sha256))
      throw Error('Missing, repeated or misordered capture '+beat);
    turn=r.turn;
    const b=Buffer.alloc(48000);
    if(r.full.length!==b.length || fs.readSync(fd,b,0,b.length,r.full.offset)!==b.length ||
       crypto.createHash('sha256').update(b).digest('hex')!==r.full.sha256)throw Error('Bad image '+beat);
    seen.add(r.full.sha256);
    const file=path.join(base,beat+'.pbm');
    fs.writeFileSync(file,Buffer.concat([Buffer.from('P4\n800 480\n'),b]));
    args.push('-delay',String(delay),file);
  }
  execFileSync('magick',[...args,'-colorspace','sRGB','-type','TrueColor',
    '-fill','#f4f0e2','-opaque','white','-fill','#040504','-opaque','black',
    '-loop','0','-layers','Optimize',out]);
  console.log(seen.size,'verified scenes in',out);
}finally{
  fs.closeSync(fd);
  fs.rmSync(base,{recursive:true,force:true});
}
