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
  label('09-K   /   THE HOURS BETWEEN    /    0.12',1008,79,24,'mono','#fd9166');
  label('Two rooms, eight moments',42,153,32,'bold');
  label('WARM WALL     /     THE SECOND CUP',42,216,25,'mono','#fd9166');
  label('SALT ORCHARD     /     FIRST CROP',858,216,25,'mono','#fd9166');
  const rows=[
    ['cup_1','pips','Eight at the door','The folded paper'],
    ['cup_2','garden_1','Two places','First green'],
    ['home_2','salt_3','At the Warm Wall','In flower'],
    ['cup_7','pear','A cup for you','Something to take home']
  ];
  for(const [index,row] of rows.entries()){
    for(let k=0;k<2;k++){
      const r=bank.records.find(a=>a.state==='hours_'+row[k]);
      const file=folder+'/'+row[k]+'.pbm',b=Buffer.alloc(48000);
      if(r.save!=='Hours.whs'||fs.readSync(fd,b,0,b.length,r.full.offset)!==b.length||crypto.createHash('sha256').update(b).digest('hex')!==r.full.sha256)throw Error('Panel mismatch');
      fs.writeFileSync(file,Buffer.concat([Buffer.from('P4\n800 480\n'),b]));
      const x=42+k*816,y=238+index*548;
      args.push('(',file,'-colorspace','sRGB','-type','TrueColor','-fill','#f5f0e1','-opaque','white','-fill','#070805','-opaque','black',')','-geometry','+'+x+'+'+y,'-composite');
      label(row[2+k],x,y+514,23,'bold');
      label('TURN '+r.turn,x+674,y+514,22,'mono','#bbb6a7');
    }
  }
  execFileSync("magick",[...args,'-strip','PNG8:build/Hours.png']);
}finally{fs.closeSync(fd);fs.rmSync(folder,{recursive:true,force:true})}
