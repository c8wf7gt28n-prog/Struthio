/* Exercise the standalone press against a second instance of the game.
 * Both input journals are optional. A missing tape must hide its menu. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url"),{chromium}=require("playwright");
const source=process.argv[2]||"build/Panel-Press.html";
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const memory=new Uint8Array(api.memory.buffer);
memory.set(fs.readFileSync("assets/ink.pak"),api.plates_buf());
const read=(k,r=0)=>api.readout(k,r);
const original=(addr,len=48000)=>{
  assert(addr,"Reference image missing");
  return Buffer.from(memory.subarray(addr,addr+len));
};
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const errors=[];
    const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1280,height:850}});
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",q=>{if(/^https?:/.test(q.url()))errors.push(q.url())});
    page.setDefaultTimeout(15000);
    const choose=key=>page.selectOption("#edition",key);
    const size=s=>page.selectOption("#size",s);
    const click=id=>page.click("#"+id);
    const download=async(id,re)=>{
      const [job]=await Promise.all([page.waitForEvent("download"),click(id)]);
      assert.match(job.suggestedFilename(),re);
      return fs.readFileSync(await job.path());
    };
    const pbm=async(re,bytes)=>{
      const header=bytes.length===48000?"P4\n800 480\n":"P4\n416 240\n";
      assert.deepEqual(await download("pbm",re),Buffer.concat([Buffer.from(header),bytes]));
    };
    const bearing=view=>page.click('#cutPanel [data-angle="'+view+'"]');
    await page.goto(pathToFileURL(source).href);
    for(const [key,file] of [["rounds","The-Night-Rounds"],["nights","Four-Nights"]]){
      const path="build/"+file+".whs";
      const present=fs.existsSync(path);
      assert.equal(await page.locator('#edition option[value="'+key+'"]').count(),present?1:0);
      if(!present)continue;
      const tape=fs.readFileSync(path);
      memory.set(tape,api.savebuf());
      assert.equal(api.decode(tape.length),1);
      assert.equal(read(280),1);
      const digest=api.digest();
      await choose(key);
      assert(await page.isHidden("#exportPanel"));
      assert(await page.isDisabled("#export")&&await page.isDisabled("#index"));
      assert(await page.isVisible("#roundNav"));
      assert.equal(await page.isVisible("#clockRow"),key==="nights");
      for(const width of [1280,830,390,320]){
        await page.setViewportSize({width,height:850});
        assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),"Overflow at "+width);
      }
      await size("full");
      if(key==="rounds"){
        assert.equal(await page.locator("#entry option").count(),8192);
        await click("showCat");await bearing(3);
        assert.equal(+await page.inputValue("#pos"),4*read(283)+3);
        await pbm(/-NW-800x480-night-rounds\.pbm$/,original(api.view_place(read(283),3)));
        await page.fill("#find","cat");
        assert.equal(await page.locator("#entry option").count(),4);
        await click("showKas");await size("small");
        await pbm(/-NE-416x240-night-rounds\.pbm$/,original(api.small_place(read(0),0),12480));
      }else{
        const n=read(281);
        assert.equal(n,384);assert.equal(await page.locator("#entry option").count(),n*8);
        assert(await page.isDisabled("#earlier"));
        assert(await page.evaluate(()=>records.every((r,i)=>
          r.stop===Math.floor(i/8)&&r.who===Math.floor(i/4)%2&&r.view===i%4&&
          r.id===game.round_step(r.stop,r.who?4:2)&&r.water===game.round_step(r.stop,r.who?25:10)&&
          !!data.book.diary[r.stop])));
        await bearing(1);await click("later");await click("showCat");
        assert.equal(+await page.inputValue("#pos"),13);
        await pbm(/-SE-800x480-four-nights-002-cat\.pbm$/,original(api.round_frame(1,1,1)));
        await page.evaluate(n=>{
          const el=document.querySelector("#stop");el.value=n;el.dispatchEvent(new Event("input"));
        },n);
        assert(await page.isDisabled("#later"));
        assert.equal(+await page.inputValue("#pos"),(n-1)*8+5);
        await click("showKas");await bearing(3);
        const big=original(api.round_frame(n-1,0,3));
        await pbm(/-NW-800x480-four-nights-384-kas\.pbm$/,big);
        await size("small");
        await pbm(/-NW-416x240-four-nights-384-kas\.pbm$/,original(api.small_round_frame(n-1,0,3),12480));
        const png=await download("png",/-NW-416x240-four-nights-384-kas\.png$/);
        assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[416,240]);
        for(const query of ["cat sleeping","Kas lantern","together"]){
          await page.fill("#find",query);
          assert(await page.evaluate(q=>match.length>0&&match.every(i=>{
            const r=records[i],at=k=>game.round_step(r.stop,k);
            if(q==="together")return at(2)===at(4);
            return q==="cat sleeping"?r.who===1&&at(18)===1:r.who===0&&at(6)===3;
          }),query),query);
          await bearing(2);
          assert(await page.evaluate(()=>$("diary").textContent.includes(data.book.diary[records[idx].stop])));
        }
      }
      assert.equal(await page.evaluate(()=>game.digest()),digest);
      await page.fill("#find","no-such-address");
      assert(await page.isHidden("#roundNav")&&await page.isHidden("#diary")&&await page.isDisabled("#png"));
      await choose("watershed");
      assert(await page.isHidden("#roundNav")&&await page.isHidden("#diary"));
      assert.equal(await page.evaluate(()=>game.readout(280,0)),0);
      console.log(file+" passed offline navigation, sizes, native bytes and journal isolation.");
    }
    await choose("512");assert(await page.isVisible("#exportPanel"));
    assert.deepEqual(errors,[]);
  }finally{await browser.close()}
})().catch(error=>{console.error(error);process.exitCode=1});
