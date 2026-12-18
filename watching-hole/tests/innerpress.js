/* Compare offline Inner Life prints to native-width and reduced bitmaps
 * from the same tape in an independent WebAssembly instance. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url"),{chromium}=require("playwright");
const source=process.argv[2]||"build/Panel-Press.html";
const journal="build/The-Other-Chair.whs";
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const errors=[],page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1280,height:980}});
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",q=>{if(/^https?:/.test(q.url()))errors.push(q.url())});
    page.setDefaultTimeout(18000);
    await page.goto(pathToFileURL(source).href);
    const choose=s=>page.selectOption("#edition",s);
    const angle=m=>page.locator('#innerViews [data-mode="'+m+'"]');
    const jump=n=>page.locator("#innerTurn").evaluate((el,v)=>{el.value=v;el.dispatchEvent(new Event("input"))},n);
    const presence=fs.existsSync(journal);
    assert.equal(await page.locator('#edition option[value="inner"]').count(),Number(presence));
    if(!presence)return;
    await choose("inner");
    assert.deepEqual(errors,[]);
    const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
    const ram=new Uint8Array(api.memory.buffer),tape=fs.readFileSync(journal);
    const read=k=>api.readout(k,0);
    ram.set(fs.readFileSync("assets/ink.pak"),api.plates_buf());
    ram.set(tape,api.savebuf());assert.equal(api.decode(tape.length),1);
    const first=read(361),last=read(5),digest=api.digest();
    assert(first>0&&last>first);
    const book=[];
    for(let t=first;t<=last;t++){
      assert.equal(api.recall(t),1);
      if(read(360)===1)book.push({t,stage:read(362),verdict:read(372),question:read(366)});
    }
    assert.equal(await page.locator("#entry option").count(),book.length);
    assert(await page.isVisible("#innerNav"));
    assert(await page.isHidden("#roundNav")&&await page.isHidden("#cutPanel")&&await page.isHidden("#exportPanel"));
    await page.click("#next");assert.equal(await page.inputValue("#pos"),"1");
    await page.click("#prev");assert.equal(await page.inputValue("#pos"),"0");
    const download=async(kind,suffix)=>{
      const [job]=await Promise.all([page.waitForEvent("download"),page.click("#"+kind)]);
      assert(job.suggestedFilename().endsWith(suffix+"."+kind));
      return fs.readFileSync(await job.path());
    };
    const all=new Set();let frames=0;
    for(const [size,width,height] of [["full",800,480],["small",416,240]]){
      await page.selectOption("#size",size);
      for(const [pos,{t,stage,verdict}] of book.entries()){
        assert.equal(api.recall(t),1);
        await jump(pos);
        assert((await page.textContent("#position")).startsWith("Turn "+t+" "));
        assert((await page.textContent("#innerStep")).endsWith(stage+" of 6"));
        const odds=await page.locator("#innerBelief div span").allTextContents();
        assert.deepEqual(odds,[0,1,2,3].map(j=>(api.readout(373,j)/100).toFixed(2)+"%"));
        assert.equal(await angle(53).isVisible(),stage===6);
        assert.equal(await angle(54).isVisible(),!!verdict);
        const modes=[52,55,56,57];
        if(stage===6)modes.push(53);
        if(verdict)modes.push(54);
        const prints=await page.evaluate(modes=>{
          const c=document.querySelector("canvas"),ctx=c.getContext("2d");
          return modes.map(m=>{
            document.querySelector('#innerViews [data-mode="'+m+'"]').click();
            const pixels=ctx.getImageData(0,0,c.width,c.height).data;
            const data=new Uint8Array(pixels.length/32);
            for(let i=0;i<pixels.length;i+=4)if(pixels[i]<128)data[i>>5]|=128>>((i>>2)&7);
            return btoa(String.fromCharCode(...data));
          });
        },modes);
        for(const [i,m] of modes.entries()){
          all.add(m);
          const addr=size==="full"?api.frame(m):api.small_frame(m);
          assert(addr);
          const body=Buffer.from(ram.subarray(addr,addr+width*height/8));
          assert(body.equals(Buffer.from(prints[i],"base64")),size+" turn "+t+" mode "+m);
          frames++;
          if(i===modes.length-1&&t===last){
            const suffix="-inner-life-"+t+"-"+m+"-"+width+"x"+height;
            const header=Buffer.from("P4\n"+width+" "+height+"\n");
            assert((await download("pbm",suffix)).equals(Buffer.concat([header,body])));
            const png=await download("png",suffix);
            assert.equal(png.readUInt32BE(16),width);assert.equal(png.readUInt32BE(20),height);
          }
        }
      }
      assert.equal(await page.evaluate(()=>game.digest()),digest);
      assert(await angle(53).isVisible());
      await angle(53).click();await jump(0);
      assert.equal(await angle(52).getAttribute("aria-pressed"),"true");
      assert(await angle(53).isHidden()&&await angle(54).isHidden());
    }
    assert(all.size>=5);
    await page.fill("#find","stage 6");
    assert.equal(await page.locator("#entry option").count(),book.filter(e=>e.stage===6).length);
    await page.fill("#find","zzzqqq");
    assert(await page.isDisabled("#pbm")&&await page.isHidden("#innerNav")&&await page.isHidden("#innerHelp"));
    await page.fill("#find","");await jump(book.length-1);
    for(const width of [1280,840,390,320]){
      await page.setViewportSize({width,height:860});
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),"Overflow at "+width);
    }
    for(const name of ["art","cutaways","512","inner","watershed"]){
      await choose(name);
      assert.equal(await page.isVisible("#innerHelp"),name==="inner");
      assert.equal(await page.isVisible("#innerNav"),name==="inner");
      assert(await page.isVisible("#paper"));
    }
    assert.deepEqual(errors,[]);
    console.log("Inner Life press passed",book.length,"turns,",frames,"prints,",all.size,"angles, rewind, PNG, PBM and narrow layout");
  }finally{await browser.close()}
})().catch(error=>{console.error(error);process.exitCode=1});
