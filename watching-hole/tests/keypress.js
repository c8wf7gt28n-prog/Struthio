/* Compare the House Key reader, including every screen in both sizes,
 * against an independent replay of the parcel lift journal. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url"),{chromium}=require("playwright");
const source=process.argv[2]||"build/Panel-Press.html";
const journal="build/The-Parcel-Lift.whs";
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const errors=[],page=await browser.newPage({offline:true,acceptDownloads:true});
    page.on("pageerror",e=>errors.push(e.message));
    page.setDefaultTimeout(8000);
    await page.goto(pathToFileURL(source).href);
    const choose=s=>page.selectOption("#edition",s);
    assert.equal(await page.locator('#edition option[value="key"]').count(),Number(fs.existsSync(journal)));
    if(!fs.existsSync(journal))return;
    await choose("key");
    assert.deepEqual(errors,[]);
    const game=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
    const ram=new Uint8Array(game.memory.buffer),tape=fs.readFileSync(journal);
    ram.set(fs.readFileSync("assets/ink.pak"),game.plates_buf());
    ram.set(tape,game.savebuf());
    assert.equal(game.decode(tape.length),1);
    const first=game.readout(347,0),end=game.readout(5,0);
    assert(first>0&&end>first);
    assert.equal(await page.locator("#entry option").count(),end-first+1);
    assert.equal(await page.isVisible("#cutPanel"),false);
    assert.equal(await page.isVisible("#keyHelp"),true);
    await page.click("#next");
    assert.equal(await page.inputValue("#pos"),"1");
    await page.click("#prev");
    assert.equal(await page.inputValue("#pos"),"0");
    const download=async(kind,turn,size)=>{
      const [job]=await Promise.all([page.waitForEvent("download"),page.click("#"+kind)]);
      assert(job.suggestedFilename().endsWith("-house-key-"+turn+"-"+size+"."+kind));
      return fs.readFileSync(await job.path());
    };
    for(const [size,width,height] of [["full",800,480],["small",416,240]]){
      await page.selectOption("#size",size);
      let mode=47;
      const modes=new Set();
      for(let t=first;t<=end;t++){
        assert.equal(game.recall(t),1);
        const station=game.readout(343,0);
        if(station>=0)mode=47+station;
        if(t===end)mode=51;
        modes.add(mode);
        const addr=size==="full"?game.frame(mode):game.small_frame(mode);
        assert(addr);
        const body=Buffer.from(ram.subarray(addr,addr+width*height/8));
        await page.selectOption("#entry",String(t-first));
        assert((await page.textContent("#position")).startsWith("Turn "+t+" "));
        const drawn=await page.evaluate(()=>{
          const c=document.querySelector("canvas");
          const pixels=c.getContext("2d").getImageData(0,0,c.width,c.height).data;
          const data=new Uint8Array(pixels.length/32);
          for(let i=0;i<pixels.length;i+=4)if(pixels[i]<128)data[i>>5]|=128>>((i>>2)&7);
          return btoa(String.fromCharCode(...data));
        });
        assert(body.equals(Buffer.from(drawn,"base64")),"Incorrect frame "+size+" turn "+t);
        if(t===end){
          const dims=width+"x"+height,header=Buffer.from("P4\n"+width+" "+height+"\n");
          assert((await download("pbm",t,dims)).equals(Buffer.concat([header,body])));
          const png=await download("png",t,dims);
          assert.equal(png.readUInt32BE(16),width);
          assert.equal(png.readUInt32BE(20),height);
        }
      }
      assert.equal(modes.size,5);
    }
    await page.fill("#find","fit the key");
    assert.equal(await page.inputValue("#pos"),String(end-first));
    await page.fill("#find","qqqqqqqq");
    assert.equal(await page.isVisible("#diary"),false);
    assert.equal(await page.isDisabled("#pbm"),true);
    await page.fill("#find","blue glass");
    assert(await page.isVisible("#paper"));
    await page.setViewportSize({width:320,height:720});
    assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    for(const key of ["art","cutaways","512","key","watershed"]){
      await choose(key);
      assert.equal(await page.isVisible("#keyHelp"),key==="key");
      assert.equal(await page.isVisible("#cutPanel"),["watershed","cutaways"].includes(key));
      assert(await page.isVisible("#paper"));
    }
    assert.deepEqual(errors,[]);
    console.log("House Key press passed",end-first+1,"turns at both sizes, PNG and PBM");
  }finally{await browser.close()}
})().catch(error=>{console.error(error);process.exitCode=1});
