/* The gallery resolves a recorded watch directly. Every saved angle must
 * agree with the same plate drawn in an independent instance of the game. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url"),{chromium}=require("playwright");
const source=process.argv[2]||"build/Panel-Press.html",file="build/Four-Years.whs";
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const errors=[],page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1280,height:960}});
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",q=>{if(/^https?:/.test(q.url()))errors.push(q.url())});
    page.setDefaultTimeout(18000);
    await page.goto(pathToFileURL(source).href);
    const choose=name=>page.selectOption("#edition",name);
    const card=q=>page.locator('#yearGrid [data-q="'+q+'"]');
    const view=n=>page.locator('#yearViews [data-view="'+n+'"]');
    const present=fs.existsSync(file);
    assert.equal(await page.locator('#edition option[value="years"]').count(),Number(present));
    assert.deepEqual(errors,[]);
    if(!present)return;
    const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
    const ram=new Uint8Array(api.memory.buffer),tape=fs.readFileSync(file);
    ram.set(fs.readFileSync("assets/ink.pak"),api.plates_buf());
    ram.set(tape,api.savebuf());assert.equal(api.decode(tape.length),1);
    const digest=api.digest();
    assert.equal(api.readout(430,0),1);assert.equal(api.readout(433,0),16);
    await choose("years");
    assert.deepEqual(errors,[]);
    assert.equal(await page.locator("#entry option").count(),16);
    assert.equal(await page.locator("#yearGrid canvas").count(),16);
    for(const id of ["roundNav","innerNav","cutPanel","exportPanel"])assert(await page.isHidden("#"+id));
    const download=async(kind,suffix)=>{
      const [job]=await Promise.all([page.waitForEvent("download"),page.click("#"+kind)]);
      assert(job.suggestedFilename().endsWith(suffix+"."+kind));
      return fs.readFileSync(await job.path());
    };
    let frames=0;
    for(const [size,width,height] of [["full",800,480],["small",416,240]]){
      await page.selectOption("#size",size);
      for(let q=0;q<16;q++){
        const i=api.readout(435,q);
        assert(i>=0);assert.equal(api.year_step(i,15),q);
        await card(q).click();
        assert.equal(await card(q).getAttribute("aria-pressed"),"true");
        assert.equal(await page.inputValue("#pos"),String(q));
        assert((await page.textContent("#position")).includes("Watch "+(i+1).toLocaleString("en-US")));
        assert.equal(await page.locator("#yearLetter p:last-child").textContent(),"Kas");
        const marks=(api.year_step(i,16)&((1<<q)-1)).toString(2).split("1").length-1;
        assert((await page.textContent("#details")).includes("· "+marks+" earlier mark"));
        assert.equal(await view(3).isVisible(),q===15);
        const shots=[[2,0],[2,1],[2,2]];
        for(const who of [0,1])for(let angle=0;angle<4;angle++)shots.push([who,angle]);
        if(q===15)shots.push([2,3]);
        const prints=await page.evaluate(shots=>{
          const c=document.querySelector("#paper canvas"),ctx=c.getContext("2d");
          return shots.map(([who,angle])=>{
            const v=who===2?angle:4+who;
            document.querySelector('#yearViews [data-view="'+v+'"]').click();
            const panel=document.getElementById("cutPanel");
            if(panel.hidden!==(who===2))throw Error("Unexpected compass");
            if(who!==2)panel.children[angle].click();
            const pixels=ctx.getImageData(0,0,c.width,c.height).data;
            const bits=new Uint8Array(pixels.length/32);
            for(let j=0;j<pixels.length;j+=4)if(pixels[j]<128)bits[j>>5]|=128>>((j>>2)&7);
            return btoa(String.fromCharCode(...bits));
          });
        },shots);
        for(const [n,[who,angle]] of shots.entries()){
          const p=size==="full"?api.year_frame(i,who,angle):api.small_year_frame(i,who,angle);
          assert(p);
          const body=Buffer.from(ram.subarray(p,p+width*height/8));
          assert(body.equals(Buffer.from(prints[n],"base64")),[size,q,who,angle].join("/"));
          frames++;
          if(q===15&&who===2&&angle===3){
            const suffix="long-years-16-anniversary-"+width+"x"+height;
            const header=Buffer.from("P4\n"+width+" "+height+"\n");
            assert((await download("pbm",suffix)).equals(Buffer.concat([header,body])));
            const png=await download("png",suffix);
            assert.equal(png.readUInt32BE(16),width);assert.equal(png.readUInt32BE(20),height);
          }
        }
      }
      await card(0).click();
      assert.equal(await view(0).getAttribute("aria-pressed"),"true");
      assert.equal(await page.evaluate(()=>game.digest()),digest);
    }
    assert.equal(frames,354);
    for(const season of ["spring","summer","autumn","winter"]){
      await page.fill("#find",season);assert.equal(await page.locator("#entry option").count(),4);
    }
    await page.click("#next");assert.equal(await page.inputValue("#pos"),"7");
    await page.click("#prev");assert.equal(await page.inputValue("#pos"),"3");
    await page.fill("#find","year 3 autumn");assert.equal(await page.inputValue("#pos"),"10");
    await card(1).click();assert.equal(await page.inputValue("#find"),"");
    await page.fill("#find","return address");assert.equal(await page.inputValue("#pos"),"0");
    await page.fill("#find","zzzqqq");
    assert(await page.isDisabled("#pbm")&&await page.isHidden("#yearNav")&&await page.isHidden("#yearHelp"));
    await page.fill("#find","");await card(15).click();await view(5).click();
    for(const width of [1280,840,390,320]){
      await page.setViewportSize({width,height:940});
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),"Overflow at "+width);
    }
    for(const name of ["art","cutaways","512","years","watershed"]){
      await choose(name);
      assert.equal(await page.isVisible("#yearHelp"),name==="years");
      assert.equal(await page.isVisible("#yearNav"),name==="years");
      assert(await page.isVisible("#paper"));
    }
    assert.deepEqual(errors,[]);
    console.log("Long Years press passed 16 letters,",frames,"prints, filters, PNG, PBM, rewind and narrow layout");
  }finally{await browser.close()}
})().catch(error=>{console.error(error);process.exitCode=1});
