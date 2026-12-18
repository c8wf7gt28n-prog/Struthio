// The Fourth Place. Preserve the order of a single crossing, and leave
// the reply to the player. These are live screens, including the table.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFileSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const bank=JSON.parse(fs.readFileSync('build/panel-bank/frames.json'));
const out='build/The-Fourth-Place.gif';
const beats=[
  ['invitation',190],['plank',160],['steam',165],['table',180],
  ['pick_0',105],['memory_0',185],['laid_0',90],
  ['pick_1',100],['memory_1',165],['laid_1',90],
  ['pick_2',105],['memory_2',180],['laid_2',90],
  ['pick_3',95],['memory_3',185],['laid_3',145],
  ['chair',220],['palm',335]
];
const fd=fs.openSync('build/panel-bank/frames.bin','r');
const seen=new Set(),args=[];
const base=fs.mkdtempSync("build/reel-");
let turn=-1;
try{
  if(fs.fstatSync(fd).size!==bank.bytes)throw Error('Incomplete frame bank');
  for(const [beat,delay=125] of beats){
    const r=bank.records.find(row=>row.state==='fourth_place_knock_'+beat);
    if(!r || r.save!=='One-Knock.whs' || r.turn<turn || seen.has(r.full.sha256))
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
