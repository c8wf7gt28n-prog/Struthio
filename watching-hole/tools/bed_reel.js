/* Rebuild the print and reel from the two live history cameras. Run
 * after make html with Playwright, Chromium and ImageMagick installed. */
"use strict";
const fs=require("node:fs"),{chromium}=require("playwright"),path=require("node:path");
const {execFileSync}=require("node:child_process"),{pathToFileURL}=require("node:url");
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 const tmp=fs.mkdtempSync("build/night-"),args=[];
 try{
  const page=await browser.newPage({offline:true});
  await page.goto(pathToFileURL(path.resolve("The-Watching-Hole.html")).href);
  await page.waitForSelector("#choices button");
  const scene=await page.evaluate(async tape=>{
    await document.fonts.ready;
    await Promise.all(["Poster","Sans","Mono"].map(key=>document.fonts.load("30px "+key)));
    if(!accept(unpack(tape)))throw Error("No journal");
    return foundBeds(read(281)).find(s=>s.together);
  },fs.readFileSync("build/Four-Nights.whs").toString("base64"));
  if(!scene)throw Error("No returning visitor in this journal");
  const {work,arrival}=scene,start=work-5,end=arrival+4;
  for(let i=start-1;i<=end;i++){
    const real=await page.evaluate(({scene,i,start,end})=>{
      const {work,arrival,room}=scene,print=i<start;
      const canvas=make("canvas");canvas.width=1680;canvas.height=print?1440:968;
      const c=canvas.getContext("2d",{alpha:false}),paper="#f5edd7",smoke="#bbc4b6",ink="#101917",warm="#f2985c",cool="#90dace";
      const v=api.round_step,tiers=["Street",...decks];
      function text(s,x,y,size,font="Mono",col=paper,align="left",max=1620){
        c.textAlign=align;c.fillStyle=col;c.font=size+"px "+font+",serif";c.fillText(s,x,y,max);
      }
      function box(x,y,w,h,col){c.fillStyle=col;c.fillRect(x,y,w,h)}
      const pixels=c.createImageData(800,480);
      function panel(k,who,cam,x,y){
        const ptr=api.round_frame(k,who,cam);if(!ptr)throw Error("Missing view "+k);
        paint(ptr,pixels);c.putImageData(pixels,x,y);
      }
      box(0,0,1680,canvas.height,ink);box(30,20,1620,2,"#725d43");
      text("THE WATCHING HOLE    /    THE NIGHT ROUNDS",30,57,22,"Mono",warm);
      text(print?rooms[room].code+"    /    "+placeName(room).toUpperCase():stamp(v(i,0)),1650,57,22,"Mono",smoke,"right");
      text("THE CAT CAME BACK",28,138,86,"Poster");
      if(print){
        text(districts[read(231,room)].toUpperCase()+"    /    "+tiers[read(232,room)].toUpperCase(),1650,131,22,"Mono",cool,"right");
        const parts=[[work-4,1,1,"The cat arrives first"],[work-1,0,1,"Kas fits the slats"],[work+1,0,1,"They sit together"],[arrival+2,1,1,"The cat returns to sleep"]];
        parts.forEach(([k,who,cam,caption],j)=>{
          const x=30+(j%2)*820,y=172+Math.floor(j/2)*564;
          if(v(k,who?4:2)!==room)throw Error("Left the room");
          box(x,y,800,3,who?cool:warm);
          text(time(v(k,0)),x,y+45,28,"Mono",who?cool:warm);
          text(caption,x+120,y+45,31,"Sans");panel(k,who,cam,x,y+62);
        });
        box(30,1310,1620,98,paper);
        text("“"+roundLine(work+1)+"”",840,1372,36,"Georgia","#16231f","center",1550);
      }else{
        text("STOP  "+(i+1)+"  /  "+read(281),1650,130,25,"Mono",smoke,"right");
        const together=v(i,4)===v(i,2);
        for(const who of [0,1]){
          const x=30+who*820,r=v(i,who?4:2),col=who?cool:warm;
          const job=who?["Walking","Sleeping","Hiding","Playing","Following"][v(i,18)]:roundJobs[v(i,6)];
          box(x,161,800,3,col);text(who?"THE CAT":"KAS",x,204,27,"Mono",col);
          text(job,x+800,204,27,"Sans",paper,"right");
          panel(i,who,who&&together?3:1,x,220);
          text(rooms[r].code+"  /  "+placeName(r),x,740,24,"Mono",paper,"left",602);
          text(tiers[read(232,r)],x+800,740,24,"Mono",col,"right");
        }
        box(30,766,1620,149,paper);
        const note=roundLine(i);c.font="33px Georgia,serif";
        const rows=[""];
        for(const word of note.split(/\s+/)){
          const next=(rows.at(-1)+" "+word).trim();
          if(c.measureText(next).width>1532)rows.push(word);else rows[rows.length-1]=next;
        }
        rows.forEach((s,j)=>text(s,65,851-(rows.length-1)*21+j*42,33,"Georgia","#1e302b"));
        for(let k=start;k<=end;k++)box(30+(k-start)*1620/(end-start+1),931,1620/(end-start+1)-5,9,k===i?paper:v(k,4)===v(k,2)?warm:v(k,4)===room?cool:"#47534b");
      }
      return canvas.toDataURL().split(",")[1];
    },{scene,i,start,end});
    const filename=i<start?"build/The-Cat-Came-Back.png":path.join(tmp,"s"+i+".png");
    fs.writeFileSync(filename,Buffer.from(real,"base64"));
    if(i>=start)args.push("-delay",String(i===work+1||i===end?330:i===work||i===arrival?245:150),filename);
  }
  execFileSync("magick",[...args,"-colors","48","-loop","0","-layers","Optimize","build/The-Night-Rounds.gif"]);
  console.log(end-start+1,"paired views",scene);
 }finally{await browser.close();fs.rmSync(tmp,{recursive:true,force:true})}
})().catch(e=>{console.error(e);process.exitCode=1});
