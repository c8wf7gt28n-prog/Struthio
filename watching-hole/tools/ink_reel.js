// A chronological passage aboard the Night Ferry. Use the actual frames
// of a single playthrough. Stop when the passenger comes aboard.
'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFileSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const bank=JSON.parse(fs.readFileSync('build/panel-bank/frames.json'));
const out='build/The-Night-Ferry.gif';
const beats=[
  ['call',175],['ticket',135],['dock',170],['wheel',160],
  ['cast_off',140],['chart_01',195],['pier_02_wide'],['pier_03_detail'],
  ['pier_04_wide'],['listen_04',155],['pier_07_detail',155],['pier_06_wide'],
  ['pier_05_wide'],['pier_09_detail'],['pier_10_wide'],['pier_10_detail',145],
  ['pier_11_wide'],['listen_11'],['pier_12_detail',145],['pier_16_wide'],
  ['pier_16_detail',150],['pier_15_wide'],['listen_15'],['pier_14_detail',155],
  ['pier_13_wide'],['terminal',165],['found',205],['aboard',310]
];
const fd=fs.openSync('build/panel-bank/frames.bin','r');
const seen=new Set(),ports=new Set(),args=[];
const base=fs.mkdtempSync("build/reel-");
let turn=-1;
try{
  if(fs.fstatSync(fd).size!==bank.bytes)throw Error('Incomplete frame bank');
  for(const [beat,delay=125] of beats){
    const r=bank.records.find(row=>row.state==='ferry_supper_'+beat);
    if(!r || r.save!=='Supper.whs' || r.turn<turn || seen.has(r.full.sha256))
      throw Error('Missing, repeated or misordered capture '+beat);
    turn=r.turn;
    if(/^R\d\d-24$/.test(r.code))ports.add(r.code);
    const b=Buffer.alloc(48000);
    if(r.full.length!==b.length || fs.readSync(fd,b,0,b.length,r.full.offset)!==b.length ||
       crypto.createHash('sha256').update(b).digest('hex')!==r.full.sha256)throw Error('Bad image '+beat);
    seen.add(r.full.sha256);
    const file=path.join(base,beat+'.pbm');
    fs.writeFileSync(file,Buffer.concat([Buffer.from('P4\n800 480\n'),b]));
    args.push('-delay',String(delay),file);
  }
  if(ports.size!==16)throw Error('The reel must call at all sixteen landings');
  execFileSync('magick',[...args,'-colorspace','sRGB','-type','TrueColor',
    '-fill','#f4f0e2','-opaque','white','-fill','#040504','-opaque','black',
    '-loop','0','-layers','Optimize',out]);
  console.log(seen.size+' verified captures across '+ports.size+' landings in '+out);
}finally{
  fs.closeSync(fd);
  fs.rmSync(base,{recursive:true,force:true});
}
