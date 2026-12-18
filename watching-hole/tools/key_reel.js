/* A print and a condensed replay. Every plate, address and line of speech
 * comes from the embedded journal. Only transit between benches is skipped. */
"use strict";
const fs=require("node:fs"),{chromium}=require("playwright"),path=require("node:path");
const {execFileSync}=require("node:child_process"),{pathToFileURL}=require("node:url");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 const tmp=fs.mkdtempSync("build/key-"),args=[];
 try{
  const page=await browser.newPage({offline:true});
  await page.goto(pathToFileURL(path.resolve("The-Watching-Hole.html")).href);
  await page.waitForSelector("#choices button");
  const [start,end]=await page.evaluate(async()=>{
    await document.fonts.ready;
    await Promise.all(["Poster","Sans","Mono"].map(key=>document.fonts.load("30px "+key)));
    if(!accept(unpack(houseTapes[2])))throw Error("No journal");
    return [read(347),read(5)];
  });
  if(!start||end-start!==30)throw Error("Unexpected key tape");
  for(let turn=start;turn<=end;turn++){
   const result=await page.evaluate(({start,turn})=>{
    if(api.recall(turn)!==1)throw Error("Could not reconstruct the bench");
    const cmd=read(20,turn),site=read(343);
    if(cmd<840||cmd>854)return null;
    if(site<0)throw Error("Expected a bench");
    const canvas=make("canvas");canvas.width=864;canvas.height=768;
    const ctx=canvas.getContext("2d",{alpha:false}),cream="#f6efd9",rust="#ffab72",ink="#111917",fog="#b9c6b9",blue="#99d6cb";
    function label(s,x,y,size,font="Mono",color=cream,align="left",w=800){
      ctx.fillStyle=color;ctx.font=size+"px "+font+",serif";ctx.textAlign=align;ctx.fillText(s,x,y,w);
    }
    function block(x,y,w,h,col){ctx.fillStyle=col;ctx.fillRect(x,y,w,h)}
    block(0,0,864,768,ink);
    label("THE WATCHING HOLE   /   THE HOUSE KEY",32,38,19,"Mono",rust);
    label(stamp(read(3)),832,38,19,"Mono",fog,"right");
    const room=rooms[read(0)];
    label((cmd===840?"Behind the blanket":houseVerb(cmd)).toUpperCase(),30,105,60,"Poster",cream,"left",506);
    label(room.code+"   /   "+room.name.toUpperCase(),832,98,18,"Mono",blue,"right",296);
    block(32,126,800,3,rust);
    const frame=ctx.createImageData(800,480);
    paint(api.frame(cmd===854?51:47+site),frame);ctx.putImageData(frame,32,129);
    const quote="“"+text(api.line()).replaceAll("'","’")+"”",lines=[""];
    ctx.font="26px Georgia,serif";
    for(const word of quote.split(" ")){
     const s=(lines.at(-1)+" "+word).trim();
     if(ctx.measureText(s).width>785)lines.push(word);else lines[lines.length-1]=s;
    }
    if(lines.length>3)throw Error("Line too wide");
    lines.forEach((s,j)=>label(s,32,675-17*(lines.length-1)+34*j,26,"Georgia"));
    const pos=turn-start;
    for(let i=0;i<=30;i++)block(32+i*18,733,14,7,i===pos?cream:i<pos?rust:"#48534c");
    label("STEP "+String(pos).padStart(2,"0")+" / 30",832,743,18,"Mono",fog,"right");
    return {cmd,src:canvas.toDataURL().split(",")[1]};
   },{start,turn});
   if(!result)continue;
   const name=path.join(tmp,turn+".png"),{cmd,src}=result;
   fs.writeFileSync(name,Buffer.from(src,"base64"));
   if(cmd===853)fs.copyFileSync(name,"build/The-House-Key.png");
   args.push("-delay",String(cmd===854?455:cmd===840||cmd>=849?325:185),name);
  }
  if(args.length!==3*13)throw Error("Missing bench action "+args.length);
  execFileSync("magick",[...args,"+dither","-colors","96","-loop","0","-layers","Optimize","build/Cutting-the-Key.gif"]);
  console.log(args.length/3,"bench views");
 }finally{await browser.close();fs.rmSync(tmp,{recursive:true,force:true})}
})().catch(e=>{console.error(e);process.exitCode=1});
