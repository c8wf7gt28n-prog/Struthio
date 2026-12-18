// Unmodified full-size shots from the first 157 hours of the wind-up route.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFileSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const bank=JSON.parse(fs.readFileSync('build/panel-bank/frames.json'));
const out='build/The-Tin-Mouse.gif';
const choose=r=>r.state.includes('_plate_')||[1,3,5,6,9,11,12,29,55,96,157].includes(+r.state.split('_')[1])&&
  (r.state.endsWith('_rail')||['005','009','029'].includes(r.state.split('_')[1]));
const beats=bank.records.filter(r=>r.save==='Winding-Key.whs'&&choose(r))
 .map(r=>[r.state,r.state.endsWith('344')?340:r.state.includes('_plate_')?193:117]);
const fd=fs.openSync('build/panel-bank/frames.bin','r');
const seen=new Set(),args=[];
const base=fs.mkdtempSync("build/reel-");
let turn=-1;
try{
  if(fs.fstatSync(fd).size!==bank.bytes)throw Error('Incomplete frame bank');
  for(const [beat,delay=125] of beats){
    const r=bank.records.find(row=>row.state===beat);
    if(r&&seen.has(r.full.sha256))continue;
    if(!r || r.save!=='Winding-Key.whs' || r.turn<turn || seen.has(r.full.sha256))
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
