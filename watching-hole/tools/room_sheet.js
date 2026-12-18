/* A print sheet of real, verified bank records. No extrapolation between frames. */
'use strict';
const fs=require('fs'),crypto=require('crypto'),{execFileSync}=require('child_process');
const root='build/panel-bank/',bank=JSON.parse(fs.readFileSync(root+'frames.json'));
const fd=fs.openSync(root+'frames.bin','r'),folder=fs.mkdtempSync('build/contact-');
const args=['-size','1700x2440','xc:#121310','-colorspace','sRGB','-type','TrueColor'];
const face=f=>'assets/fonts/'+f+'.ttf';
const label=(s,x,y,n,f='mono',ink='#ece7d9')=>args.push('-font',face(f),'-fill',ink,'-pointsize',String(n),'-annotate','+'+x+'+'+y,s);
try{
  label('THE WATCHING HOLE',40,96,90,'display');
  label('09-K   /   THE DEEP END    +    ROOM HISTORY',1008,79,24,'mono','#fd9166');
  label('B6-04     Lower Reservoir',42,153,32,'bold');
  label('BEFORE THE DRAIN',42,216,25,'mono','#fd9166');
  label('AFTER THE DRAIN',858,216,25,'mono','#fd9166');
  const rows=[['full_0','dry_0','Entrance'],['full_1','dry_1','Diving board'],['basin_0','chalk_floor_0','Cutaway · NE'],['basin_2','chalk_floor_2','Cutaway · SW']];
  for(const [index,row] of rows.entries()){
    for(let k=0;k<2;k++){
      const r=bank.records.find(a=>a.state==='deep_end_'+row[k]);
      const file=folder+'/'+row[k]+'.pbm',b=Buffer.alloc(48000);
      if(r.save!=='Deep-End.whs'||fs.readSync(fd,b,0,b.length,r.full.offset)!==b.length||crypto.createHash('sha256').update(b).digest('hex')!==r.full.sha256)throw Error('Panel mismatch');
      fs.writeFileSync(file,Buffer.concat([Buffer.from('P4\n800 480\n'),b]));
      const x=42+k*816,y=238+index*548;
      args.push('(',file,'-colorspace','sRGB','-type','TrueColor','-fill','#f5f0e1','-opaque','white','-fill','#070805','-opaque','black',')','-geometry','+'+x+'+'+y,'-composite');
      label(row[2],x,y+514,23,'bold');
      label('TURN '+r.turn,x+674,y+514,22,'mono','#bbb6a7');
    }
  }
  execFileSync("magick",[...args,'-strip','PNG8:build/Lower-Reservoir.png']);
}finally{fs.closeSync(fd);fs.rmSync(folder,{recursive:true,force:true})}
