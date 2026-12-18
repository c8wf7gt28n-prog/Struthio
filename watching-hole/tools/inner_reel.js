/* Re-project the same workroom history. Build after make html. Copies the
 * native plates without stretching or interpolating any of their pixels. */
"use strict";
const fs=require("node:fs"),{chromium}=require("playwright"),path=require("node:path");
const {execFileSync}=require("node:child_process"),{pathToFileURL}=require("node:url");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 const tmp=fs.mkdtempSync("build/reel-"),args=[];
 try{
  const page=await browser.newPage({offline:true});
  await page.goto(pathToFileURL(path.resolve("The-Watching-Hole.html")).href);
  await page.waitForSelector("#choices button");
  const scenes=await page.evaluate(async()=>{
    await document.fonts.ready;
    await Promise.all(["Poster","Sans","Mono"].map(key=>document.fonts.load("30px "+key)));
    if(!accept(unpack(innerTapes[4])))throw Error("Missing workroom tape");
    const take=(i,mode,t,s,delay=270)=>({i,mode,t,s,delay});
    const result=[take(-1,55,"The inner life",ilMade[0],365)];
    for(let i=read(418);i<read(281);i++){
      const event=api.round_step(i,32),stage=api.round_step(i,34);
      if(event===1&&[0,3].includes(stage))result.push(take(i,0,"Found   /   "+ilNouns[api.round_step(i,33)],ilMoment(i),335));
      if(event!==2)continue;
      result.push(take(i,stage===3?55:52,ilTitles[stage],stage===6?"From this side of the model I can see right into my own room.":ilMoment(i),stage===6?400:330));
      if(stage===2)result.push(take(i,56,"The wire","I’ll go first. Give it back exactly the way you heard it.",275));
      if(stage===4)result.push(take(i,56,"Three photographs","I turned the photographs over before I asked. How far back can you see?",315));
      if(stage===5)result.push(take(i,57,"The other side","I moved my head to the left. The light inside the little room went out.",305));
      if(stage===6){
        result.push(take(i,53,"A place for you","I built a chair on the other side of the wall. I don’t know how long your legs are.",360));
        result.push(take(i,57,"The other chair","I keep getting up to offer you my seat.",440));
        break;
      }
    }
    return result;
  });
  for(let idx=0;idx<scenes.length;idx++){
   const scene=scenes[idx];
   const encoded=await page.evaluate(({scene,idx,count})=>{
     const {i,mode,t,s}=scene;
     if(i<0){if(!api.recall(read(361)))throw Error("Missing beginning")}
     else if(!api.recall(read(5)))throw Error("Lost the present");
     const canvas=make("canvas");canvas.width=864;canvas.height=788;
     const g=canvas.getContext("2d",{alpha:false});
     const paper="#f4eedc",rust="#f5a672",cool="#a9d5c4",grey="#b3bfb2";
     function label(s,x,y,size,font="Mono",col=paper,align="left",width=796){
        g.textAlign=align;g.fillStyle=col;g.font=size+"px "+font+",serif";g.fillText(s,x,y,width)
     }
     function bar(x,y,w,h,c){g.fillStyle=c;g.fillRect(x,y,w,h)}
     bar(0,0,864,788,"#101915");
     const when=i<0?read(3):api.round_step(i,0),room=i<0?read(363):api.round_step(i,2);
     label("THE WATCHING HOLE    /    09-K",32,42,20,"Mono",rust);
     label(stamp(when),832,42,19,"Mono",grey,"right");
     label(t.toUpperCase(),30,111,64,"Poster",paper,"left",590);
     label(i<0?"I   /   00":"I   /   "+String(i+1).padStart(3,"0"),832,105,23,"Mono",cool,"right",170);
     bar(32,131,800,3,rust);
     const ptr=i<0?api.frame(mode):mode?api.inner_frame(i,mode):api.round_frame(i,0,0);
     if(!ptr)throw Error("Empty image at "+i);
     const pixels=g.createImageData(800,480);paint(ptr,pixels);g.putImageData(pixels,32,134);
     const lines=[""];g.font="26px Georgia,serif";
     for(const word of ("“"+s+"”").split(" ")){
        const n=(lines.at(-1)+" "+word).trim();
        if(g.measureText(n).width>786)lines.push(word);else lines[lines.length-1]=n;
     }
     if(lines.length>3)throw Error("Too long");
     lines.forEach((s,j)=>label(s,32,681-17*(lines.length-1)+j*34,26,"Georgia"));
     label(rooms[room].code+"   /   "+placeName(room).toUpperCase(),32,756,18,"Mono",cool,"left",464);
     for(let j=0;j<count;j++)bar(832-(count-j)*22,744,18,9,j<idx?rust:j===idx?paper:"#3a4c43");
     return canvas.toDataURL().split(",")[1];
   },{scene,idx,count:scenes.length});
   const file=path.join(tmp,idx+".png");
   fs.writeFileSync(file,Buffer.from(encoded,"base64"));
   if(idx===scenes.length-1)fs.copyFileSync(file,"build/The-Other-Chair.png");
   args.push("-delay",String(scene.delay),file);
  }
  execFileSync("magick",[...args,"+dither","-colors","100","-loop","0","-layers","Optimize","build/Her-Side-of-the-Glass.gif"]);
  const proof=await page.evaluate(()=>{
    const c=make("canvas");c.width=1680;c.height=1460;const ctx=c.getContext("2d",{alpha:false});
    const color="#f4eedc",rust="#f5a672",mint="#a9d5c4",ink="#101915";
    function put(t,x,y,size,f="Mono",col=color,align="left",w=1616){
      ctx.font=size+"px "+f+",serif";ctx.textAlign=align;ctx.fillStyle=col;ctx.fillText(t,x,y,w)
    }
    ctx.fillStyle=ink;ctx.fillRect(0,0,c.width,c.height);
    put("THE WATCHING HOLE   /   THE INNER LIFE",30,52,24,"Mono",rust);
    put("TWO JOURNALS   /   09-K",1650,52,24,"Mono",mint,"right");
    put("WHAT SHE DID WITH THE DOOR",28,140,89,"Poster");
    let left,right;
    for(const branch of [0,1]){
      if(!accept(unpack(innerTapes[4+branch])))throw Error("No last door");
      const witness=read(373,3);
      for(let j=read(418);j<read(281);j++){
        if(api.round_step(j,32)!==3)continue;
        const x=30+820*branch;
        const plate=ctx.createImageData(800,480);
        const k=branch?55:56;
        put(branch?"Twelve days away":"Three replies",x,211,39,"Sans",branch?rust:mint);
        paint(api.inner_frame(j,k),plate);ctx.putImageData(plate,x,235);
        put("WITNESS   /   "+(witness/100).toFixed(2)+"%",x,765,24,"Mono",branch?rust:mint);
        put(stamp(api.round_step(j,0)),x+800,765,24,"Mono",color,"right");
        paint(api.inner_frame(j,54),plate);ctx.putImageData(plate,x,792);
        const lines=branch?["“I put the screws in from this side.","I want to be here tomorrow.”"]:["“I kept one hinge. The door can open","the width of a finger.”"];
        lines.forEach((t,i)=>put(t,x,1345+i*46,36,"Georgia",color,"left",792));
        if(branch)right=j;else left=j;
        break;
      }
    }
    if(!left||!right)throw Error("No hinge");
    return c.toDataURL().split(",")[1];
  });
  fs.writeFileSync("build/The-Last-Door.png",Buffer.from(proof,"base64"));
  console.log(scenes.length,"views plus both outcomes");
 }finally{await browser.close();fs.rmSync(tmp,{recursive:true,force:true})}
})().catch(e=>{console.error(e);process.exitCode=1});
