// Two columns of playable, unmarked arrival views. Select by address and
// fetch each one-line observation from the corresponding camera in the atlas.
'use strict';
const fs=require('node:fs'),crypto=require('node:crypto'),path=require('node:path');
const {execFileSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const bank=JSON.parse(fs.readFileSync('build/panel-bank/frames.json'));
const {rooms,districts}=JSON.parse(fs.readFileSync('build/atlas.json'));
const out='build/Ferry-Landings.png',pad=i=>String(i).padStart(2,'0');
const labels=[],photos=[],seen=new Set();
const paper='#f5efdf',accent='#ec986b',quiet='#c8c4b9',background='#161713';
function type(x,y,text,size,face='mono',color=paper){
  labels.push('-fill',color,'-pointsize',String(size),'-font','assets/fonts/'+face+'.ttf',
    '-annotate','+'+x+'+'+y,text);
}
type(44,24,'THE SIXTEEN LANDINGS',92,'display');
type(47,129,'THE WATCHING HOLE    /    THE NIGHT FERRY',26,'mono',accent);
type(1450,45,'AETHELGARD',49,'display');
type(1452,129,'WH   /   0.12.0',23,'mono',quiet);
const base=fs.mkdtempSync('build/landing-');
const fd=fs.openSync('build/panel-bank/frames.bin','r');
try{
  if(fs.fstatSync(fd).size!==bank.bytes)throw Error('Incomplete panel bank');
  for(let i=0;i<16;i++){
    const code='R'+pad(i+1)+'-24';
    const frame=bank.records.find(r=>r.code===code&&r.state==='intact'&&r.view===0&&r.mode===0);
    if(!frame||rooms[frame.id].code!==code||frame.full.length!==48000)
      throw Error('Missing landing '+code);
    const b=Buffer.alloc(48000),file=path.join(base,pad(i)+'.pbm');
    if(fs.readSync(fd,b,0,b.length,frame.full.offset)!==48000||
       crypto.createHash('sha256').update(b).digest('hex')!==frame.full.sha256||
       seen.has(frame.full.sha256))throw Error('Invalid or repeated image at '+code);
    seen.add(frame.full.sha256);
    fs.writeFileSync(file,Buffer.concat([Buffer.from('P4\n800 480\n'),b]));
    const x=44+820*(i%2), y=205+612*Math.floor(i/2);
    photos.push('(',file,'-colorspace','sRGB','-type','TrueColor',
      '-fill',paper,'-opaque','white','-fill','#060705','-opaque','black',')',
      '-geometry','+'+x+'+'+y,'-composite');
    type(x,y+493,districts[i].toUpperCase(),32,'bold');
    type(x+698,y+497,code,26,'mono',accent);
    type(x,y+539,rooms[frame.id].views[0].purpose,26,'body',quiet);
  }
  execFileSync('magick',['-size','1708x5104','xc:'+background,...photos,'+repage',
    '-gravity','NorthWest',...labels,'-depth','8','-strip','-define','png:exclude-chunk=date,time',out]);
  console.log(seen.size+' verified landing views in '+out);
}finally{
  fs.closeSync(fd);
  fs.rmSync(base,{recursive:true,force:true});
}
