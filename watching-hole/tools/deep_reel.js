// Unmodified full-size shots from the completed, replayable bath sequence.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFileSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const bank=JSON.parse(fs.readFileSync('build/panel-bank/frames.json'));
const out='build/The-Deep-End.gif';
const beats=[
  ["full_0",215],["full_1",145],["full_2",138],["full_3",172],
  ["basin_0",128],["basin_1",92],["basin_2",92],["basin_3",120],
  ["valve",188],["dry_0",228],["dry_1",175],["dry_2",148],["dry_3",155],
  ["work",138],["stool",94],["cross",112],["outline",225],
  ["hood",121],["lamp",145],["glass",286],["passage",164],["friends",270]
];
const fd=fs.openSync('build/panel-bank/frames.bin','r');
const seen=new Set(),args=[];
const base=fs.mkdtempSync("build/reel-");
let turn=-1;
try{
  if(fs.fstatSync(fd).size!==bank.bytes)throw Error('Incomplete frame bank');
  for(const [beat,delay=125] of beats){
    const r=bank.records.find(row=>row.state==='deep_end_'+beat);
    if(!r || r.save!=='Deep-End.whs' || r.turn<turn || seen.has(r.full.sha256))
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
