/* Real offline player. Use the chart and the cabin artwork as input. */
const {chromium}=require("playwright"),fs=require("node:fs"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    for(const pair of [true,false]){
      const width=pair?390:1340;
      const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width,height:865}});
      const errors=[];
      page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
      page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
      page.setDefaultTimeout(7000);
      const click=name=>page.getByRole("button",{name,exact:true}).first().click();
      const hit=s=>page.locator(s).first().click();
      const act=id=>hit('[data-cmd="'+id+'"]:enabled');
      const nav=t=>hit('[data-tab="'+t+'"]');
      const read=k=>page.evaluate(k=>read(k),k);
      const mode=()=>page.evaluate(()=>activeMode);
      const ready=()=>page.waitForFunction(()=>document.querySelector("#choices button"));
      const words=()=>page.evaluate(()=>[...wordAccess().ids].filter(id=>id.startsWith("f")).sort());
      const shot=async n=>{
        await page.evaluate(()=>document.fonts.ready);
        assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
        await page.screenshot({path:"build/ferry-"+width+"-"+n+".png",fullPage:true});
      };
      const tap=async(x,y)=>{
        const screen=page.locator("#screen");
        await screen.scrollIntoViewIfNeeded();
        const box=await screen.boundingBox();
        await page.mouse.click(box.x+box.width*x/800,box.y+box.height*y/480);
      };
      const chart=async p=>{
        await nav("map");assert.equal(await mode(),9);
        const i=p-1;
        await tap(68+i%4*122,64+Math.floor(i/4)*116);
        assert.equal(await page.evaluate(()=>seaTarget),p);
        if(p===4)await shot("chart");
        for(let j=0;j<14&&await read(68)!==p;j++)await hit('#choices .primary[data-cmd]');
        assert.equal(await read(68),p);
      };
      await page.goto(url);await ready();
      if(pair)await hit("#audio");
      await hit("#files");
      await click("Night Ferry · "+(pair?"With Eight":"Sail alone"));await click("Continue");
      assert.equal(await read(67),1);assert.equal(await read(74),229+Number(pair));
      assert.deepEqual(await words(),[]);await shot("opening");
      for(const id of [609,610,611,612])await act(id);
      assert.deepEqual(await words(),["f00"]);assert.equal(await read(68),pair?16:1);
      const port=await read(78);
      await hit('#choices .route[data-cmd]:enabled');
      assert.notEqual(await read(0),port);
      await hit('[data-walk="'+port+'"]');
      assert.equal(await read(0),port);
      let mask=0;
      for(const [p,b] of (pair?[[15,4],[11,2],[4,1]]:[[4,1],[11,2],[15,4]])){
        await chart(p);await act(513);await act(630);
        mask|=b;assert.equal(await read(71),mask);
        if(p===4)await shot("horn");
        await nav("past");await click("Earlier");assert.equal(await read(71),mask^b);
        await click("See this map");assert.equal(await mode(),9);
        await click("Live");assert.equal(await read(71),mask);
      }
      assert.deepEqual(await words(),["f00","f01","f02","f03"]);
      await nav("map");await click("Cabin register");assert.equal(await mode(),16);
      await click("Map of Aethelgard");assert.equal(await mode(),1);
      await chart(8);await act(631);await shot("register");
      assert(await page.evaluate(()=>$("expand").getBoundingClientRect().bottom<=$("screen").getBoundingClientRect().top));
      const good=await read(72),bad=(good+1)%8;
      await act(632+bad);assert.equal(await read(73),1<<bad);
      await page.reload();await ready();assert.equal(await read(73),1<<bad);
      if(pair)await tap(182+104*(good%2),(good<4?360:213)+(good&2)*29);
      else await page.keyboard.press(String(good+1));
      assert.equal(await read(67),7);assert((await words()).includes("f04"));
      await act(640);await shot("boarding");await act(pair?642:641);
      if(pair){
        await page.evaluate(()=>{park();const now=Date.now();catchUp(now-240000,now);store(now);drawUI()});
        assert.equal(await read(75),4);assert.equal(await mode(),0);
        await act(1030);assert.equal(await read(75),10);
      }
      await act(643);assert.equal(await read(67),pair?12:11);assert.equal((await words()).length,6);
      await hit("#files");const d=page.waitForEvent("download");
      await click("Export save");const data=fs.readFileSync(await(await d).path());assert.equal(data[3],7);
      await page.keyboard.press("Escape");
      await page.reload();await ready();assert.equal(await read(67),pair?12:11);
      await act(644);await chart(5);assert.equal(await read(67),pair?14:13);
      await hit("#files");
      await page.locator("#upload").setInputFiles({name:"Ten.whs",mimeType:"application/octet-stream",buffer:data});
      await click("Continue");assert.equal(await read(67),pair?12:11);
      // A v6 local record, from the old page at this same path, must migrate
      // once, keep its key choice, and remain readable by the older build.
      const key=fs.readFileSync("extras/panel-bank/"+(pair?"Two-Keys":"One-Key")+".whs").toString("base64");
      const original=await page.evaluate(tape=>{
        const prior=JSON.stringify({tape,at:Date.now(),carry:0,realTime:false});
        localStorage.setItem("wh.tape.v6.0",prior);localStorage.removeItem(storageKey);
        parked=Date.now();return prior;
      },key);
      await page.reload();await ready();
      assert.equal(await read(67),0);assert.equal(await read(57),pair?13:12);
      await act(608);assert.equal(await read(74),pair?230:229);
      assert.equal(await page.evaluate(()=>localStorage.getItem("wh.tape.v6.0")),original);
      assert.deepEqual(errors,[]);await page.close();
      console.log("Ferry UI passed",width,"chart and cabin controls, shore return, word access, recall, reload, v7 export/import and free sailing.");
    }
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
