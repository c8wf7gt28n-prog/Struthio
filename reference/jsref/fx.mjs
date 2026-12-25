// STRUTHIO ARCADE · impact effects: feathers, sparks, dust, dart streaks and the
// gold rain of a cleared round. Drawn from the tick's events only; nothing here
// is read by the sim. Each mote's place is a function of its age, so the list
// needs no stepping, and time can run slow in a replay.
import{projectAnchoredY}from './camera.mjs';
const MAX=320;
const PLUMES=Object.freeze({
PLAYER:['white','chromeLight','cyanLight','cyan'],
BOUNDER:['lavaHot','ember','goldLight'],
HUNTER:['chromeLight','chrome','chromeDark'],
SHADOW:['cyan','cyanDark','cyanLight'],
});
const SPARKS=['white','goldLight','gold','ember'],RINGS=['white','cyanLight','cyan','goldLight'],GOLDS=['white','goldLight','gold','goldLight'];
export class Fx{
constructor(){this.seed=1;this.clear();}
clear(){this.list=[];}
rnd(){let x=this.seed;x^=x<<13;x^=x>>>17;x^=x<<5;this.seed=x>>>0;return this.seed/4294967296;}
// x, top: sim px of the bird's centre line and sprite top (as score popups use).
burst(shape,n,x,top,now,{tones,speed=1.6,life=34,lift=0,gravity=.05,drag=.05,rise=0,arc=Math.PI*2,aim=-Math.PI/2}){
for (let i=0;i<n;i++){
const a=aim+(this.rnd()-.5)*arc,v=speed*(.35+this.rnd()*.65);
this.list.push({shape,x,top,oy:rise,vx:Math.cos(a)*v,vy:Math.sin(a)*v-lift,g:gravity*(.7+this.rnd()*.6),drag,
born:now,life:life*(.6+this.rnd()*.4),tone:tones[Math.floor(this.rnd()*tones.length)],phase:this.rnd()*6.28});
}
if (this.list.length>MAX) this.list.splice(0,this.list.length-MAX);
}
feathers(cls,n,x,top,now){this.burst('FEATHER',n,x,top,now,{tones:PLUMES[cls]||PLUMES.BOUNDER,speed:3.1,life:78,lift:.5,gravity:.035,drag:.085});}
flap(x,top,now){if (this.rnd()<.3) this.burst('FEATHER',1,x,top,now,{tones:PLUMES.PLAYER,speed:1,life:54,gravity:.03,drag:.07,rise:6,aim:Math.PI/2,arc:2});}
clash(x,top,now){this.burst('SPARK',10,x,top,now,{tones:SPARKS,speed:3.4,life:16,gravity:.12});}
win(cls,x,top,now){this.feathers(cls,18,x,top,now);this.burst('SPARK',16,x,top,now,{tones:SPARKS,speed:4.6,life:24,gravity:.1});}
death(x,top,now){this.feathers('PLAYER',24,x,top,now);this.burst('SPARK',12,x,top,now,{tones:['ember','lavaHot','goldLight'],speed:3.6,life:26,gravity:.06});}
land(x,top,now){for (const aim of[Math.PI,0]) this.burst('MOTE',4,x,top,now,{tones:['cyanGhost','whiteGhost','goldLight'],speed:1.5,life:18,gravity:-.01,rise:12,aim,arc:.5,drag:.1});}
dart(side,x,top,now){this.burst('STREAK',12,x,top,now,{tones:['cyanGhost','whiteGhost','cyanLight'],speed:2.4,life:20,gravity:0,drag:.12,aim:side==='LEFT'?-.6:Math.PI+.6,arc:.7});}
egg(x,top,now){this.burst('SPARK',10,x,top,now,{tones:GOLDS,speed:2.2,life:28,lift:.6,gravity:.05});}
ring(x,top,now){this.burst('SPARK',18,x,top,now,{tones:RINGS,speed:3.2,life:34,gravity:.02,drag:.08});}
goldRing(x,top,now){this.burst('SPARK',56,x,top,now,{tones:GOLDS,speed:6.4,life:58,gravity:.04,drag:.06});}
// The gold rain falls on the screen, not in the world.
rain(now){
for (let i=0;i<90;i++) this.list.push({shape:'RAIN',screen:true,x:this.rnd()*256,top:-8,oy:0,vx:0,vy:1.3+this.rnd()*1.5,g:0,drag:0,
born:now+this.rnd()*70,life:190,tone:GOLDS[Math.floor(this.rnd()*GOLDS.length)],phase:this.rnd()*6.28});
}
draw(scene,ascent,now,z){
let kept=0;
for (const m of this.list){
const age=now-m.born;
if (age>=m.life) continue;
this.list[kept++]=m;
if (age<0) continue;
const left=1-age/m.life;
if (left<.3&&(Math.floor(age)&1)) continue;
// drag: distance covered approaches v/drag
const reach=m.drag?(1-Math.exp(-m.drag*age))/m.drag:age;
const sway=m.shape==='FEATHER'||m.shape==='RAIN'?Math.sin(age*.13+m.phase):0;
const x=m.x+m.vx*reach+sway*(m.shape==='FEATHER'?3:2);
const base=m.screen?m.top:projectAnchoredY(ascent,m.top,25)+13;
const y=base+m.oy+m.vy*reach+m.g*age*age*.5/(1+m.drag*age);
if (y<-6||y>390) continue;
for (const shift of m.screen?[0]:[-256,0,256]){
const sx=x+shift;
if (sx<-6||sx>262) continue;
this.mote(scene,m,sx,y,sway,left,z);
}
}
this.list.length=kept;
}
mote(scene,m,x,y,sway,left,z){
if (m.shape==='FEATHER'){
// a bright vane with a slim quill, rocking as it falls
const tilt=sway*1.2;
scene.swatch(m.tone,x-2,y-tilt*.6,2,1,z);
scene.swatch(m.tone,x,y,2,1.34,z);
scene.swatch('whiteGhost',x+2,y+tilt*.6,1.67,.67,z);
}else if (m.shape==='STREAK') scene.swatch(m.tone,x-6*left,y,12*left,.67,z);
else if (m.shape==='RAIN') scene.swatch(m.tone,x,y,Math.max(.34,Math.abs(sway)*2),2,z);
else{const size=m.shape==='SPARK'?.67+left:1;scene.swatch(m.tone,x-size/2,y-size/2,size,size,z);}
}
}
