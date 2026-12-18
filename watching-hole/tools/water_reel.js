/* Four synchronized 800 x 480 game views, with the actual readout strip
   for each gauge. Launch a legal release and stop at 15 minute intervals.
   Run after make html. Requires Chromium (Playwright) and ImageMagick. */
"use strict";
const fs=require("node:fs"),{chromium}=require("playwright"),path=require("node:path");
const {execFileSync}=require("node:child_process"),{pathToFileURL}=require("node:url");
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 const folder=fs.mkdtempSync("build/flow-"),args=[];
 try{
  const p=await b.newPage({offline:true});
  await p.goto(pathToFileURL(path.resolve("The-Watching-Hole.html")).href);
  await p.waitForSelector("#choices button");
  await p.evaluate(async()=>{
    await document.fonts.ready;
    if(!accept(unpack(ferryTapes[1]))||![712,752,761,802].every(c=>api.play(c)===1))throw Error("Start");
    await Promise.all(["Poster","Sans","Mono"].map(key=>document.fonts.load("30px "+key)));
  });
  for(let i=-1;i<=10;i++){
    const data=await p.evaluate(i=>{
      if(i>=0&&api.play(i?803:48016)!==1)throw Error("Interrupted pulse");
      const w=1672,h=1372,film=make("canvas");film.width=w;film.height=h;
      const c=film.getContext("2d"),bone="#f3e7cb",coal="#101715",turquoise="#8dd8cc",rust="#ff9961",smoke="#b7b6a4";
      function box(x,y,s,t,color){c.fillStyle=color;c.fillRect(x,y,s,t)}
      function type(x,y,s,size,face="Mono",color=bone,a="left"){
        c.font=size+"px "+face+",monospace";c.fillStyle=color;c.textAlign=a;c.fillText(s,x,y);
      }
      box(0,0,w,h,coal);box(28,21,w-56,2,"#806248");
      type(29,54,"THE WATCHING HOLE     /     09-K     /     CHALK QUAY",20,"Mono",rust);
      type(27,122,"THE WATERSHED",78,"Poster");
      type(446,117,"One release, four floors",32,"Sans",smoke);
      type(w-27,56,stamp(read(3)),25,"Mono",smoke,"right");
      type(w-27,118,i<0?"BEFORE RELEASE":(i<4?"TANK OPEN":"TANK CLOSED")+"   /   +"+String(i*15).padStart(3,"0")+" MIN",49,"Poster",i>=0&&i<4?rust:turquoise,"right");
      const sites=[16,512,544,576],orient=[3,0,0,2];
      const pixel=c.createImageData(800,480);
      for(let k=0;k<4;k++){
        const r=sites[k],x=28+(k%2)*816,y=151+Math.floor(k/2)*559,depth=read(241,r),wet=read(249,r)>read(270,r);
        box(x-1,y-1,802,545,wet?turquoise:"#484f45");box(x,y,800,543,"#1e2925");
        box(x,y,6,63,wet?turquoise:"#6f7564");
        type(x+17,y+42,["STREET","DISPATCH","PUMPWORKS","LODGINGS"][k],37,"Poster",wet?turquoise:bone);
        type(x+205,y+39,rooms[r].code,22,"Mono",smoke);
        type(x+390,y+40,read(249,r)+" L/min",24,"Mono",wet?turquoise:smoke);
        type(x+781,y+45,depth+" mm",45,"Poster",wet?turquoise:bone,"right");
        paint(api.view_place(r,orient[k]),pixel);c.putImageData(pixel,x,y+63);
        const peak=read(242,r);
        box(x+1,y+59,Math.min(798,depth*2),4,turquoise);
        box(x+1+Math.min(795,peak*2),y+54,4,9,rust);
      }
      box(28,1279,1616,1,"#806248");
      type(28,1324,"38,400 L    /    15 min per passage",28,"Mono",bone);
      box(820,1307,46,9,turquoise);type(882,1323,"Water depth",24,"Sans",smoke);
      box(1095,1300,6,23,rust);type(1118,1323,"High mark",24,"Sans",smoke);
      box(1326,1300,9,23,turquoise);type(1354,1323,"Test water passing",24,"Sans",smoke);
      return film.toDataURL().split(",")[1];
    },i);
    const f=path.join(folder,"turn-"+i+".png");fs.writeFileSync(f,Buffer.from(data,"base64"));
    if(i===2)fs.copyFileSync(f,"build/The-Watershed.png");
    args.push("-delay",String(i<0||i===10?195:i===2?155:107),f);
  }
  execFileSync("magick",[...args,"-colors","48","-loop","0","-layers","Optimize","build/The-Watershed.gif"]);
  console.log("12 synchronized observations from 4 gauges.");
 }finally{await b.close();fs.rmSync(folder,{recursive:true,force:true})}
})().catch(e=>{console.error(e);process.exitCode=1});
