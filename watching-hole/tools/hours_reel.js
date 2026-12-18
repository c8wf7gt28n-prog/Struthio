// Unmodified full-size shots from the completed, replayable visit and orchard walk.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFileSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const bank=JSON.parse(fs.readFileSync('build/panel-bank/frames.json'));
const out='build/The-Hours-Between.gif';
const beats=[
  ["cup_0",172],["cup_1",139],["cup_2",205],["home_2",126],["cup_3",130],
  ["cup_4",117],["cup_5",99],["cup_6",158],["cup_7",186],
  ["garden_0",142],["pips",139],["pan",93],["wick",140],
  ["garden_1",139],["salt_1",95],["salt_2",95],["garden_2",141],["moth",164],
  ["garden_3",174],["ripe",104],["pear",220],["two_halves",157],
  ...Array.from({length:28},(_,j)=>['weather_'+String(j).padStart(2,'0'),j===0?105:j===27?91:29]),
  ["bearing_1",93],["bearing_2",92],["bearing_3",166]
];
const fd=fs.openSync('build/panel-bank/frames.bin','r');
const seen=new Set(),args=[];
const base=fs.mkdtempSync("build/reel-");
let turn=-1;
try{
  if(fs.fstatSync(fd).size!==bank.bytes)throw Error('Incomplete frame bank');
  for(const [beat,delay=125] of beats){
    const r=bank.records.find(row=>row.state==='hours_'+beat);
    if(!r || r.save!=='Hours.whs' || r.turn<turn || seen.has(r.full.sha256))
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
