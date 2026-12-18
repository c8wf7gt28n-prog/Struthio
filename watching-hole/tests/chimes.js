// Drive the player and compare an exported phrase to its own earlier take.
// No simulated scores or browser audio mocks are needed for playback.
'use strict';
const {chromium}=require('playwright');
const assert=require('node:assert/strict'),fs=require('node:fs');
const url=require('node:url').pathToFileURL(require('node:path').resolve('The-Watching-Hole.html')).href;
const key=fs.readFileSync('extras/panel-bank/Two-Keys.whs').toString('base64');
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1300,height:890}});
    const errors=[];
    page.setDefaultTimeout(7000);page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);
    await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()],$("screen").toDataURL()]);
    const wav=async()=>{
      const [f]=await Promise.all([page.waitForEvent("download"),page.click("#kcSave")]);
      assert.match(f.suggestedFilename(),/^Kas-Day-\d+\.wav$/);
      const pcm=fs.readFileSync(await f.path());
      assert.equal(pcm.toString("ascii",0,4),"RIFF");assert.equal(pcm.readUInt32LE(4),pcm.length-8);
      assert.equal(pcm.toString("ascii",8,16),"WAVEfmt ");assert.equal(pcm.readUInt16LE(20),1);
      assert.equal(pcm.readUInt16LE(22),1);assert.equal(pcm.readUInt32LE(24),22050);
      assert.equal(pcm.readUInt16LE(34),16);assert.equal(pcm.toString("ascii",36,40),"data");
      assert.equal(pcm.readUInt32LE(40),pcm.length-44);
      let peak=0;
      for(let i=44;i<pcm.length;i+=2)peak=Math.max(peak,Math.abs(pcm.readInt16LE(i)));
      assert(peak>1000&&peak<32767);
      return pcm;
    };
    const [start,known,num]=await page.evaluate(b=>{
      const act=c=>{if(api.play(c)!==1)throw Error("Could not play "+c)};
      if(!accept(unpack(b)))throw Error("Tape unavailable");
      act(712);act(752);const start=read(4);
      openChimes();if(popup.open)throw Error("Premature music");
      act(1024+7*1440);
      if(read(191)!==6)throw Error("No wind chime made in seven days");
      const known=read(4),num=read(181);act(1024+1440);
      tab="scene";drawUI();return [start,known,num];
    },key);
    const live=await state();
    await page.click('#lifeMusic');await page.waitForSelector('#kcPlay');
    assert.equal(await page.getAttribute('#kcSound','aria-pressed'),'false');
    assert.equal(await page.locator('.kcKey').count(),4);
    assert(await page.locator('#kcDay option').count()>=8);
    for(const width of [320,390,800,1300]){
      await page.setViewportSize({width,height:890});
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth),'Overflow '+width);
    }
    const first=await wav();
    await page.click('[aria-label="Previous day"]');
    assert(!first.equals(await wav()));
    await page.click('[aria-label="Next day"]');assert(first.equals(await wav()));
    await page.click('#kcPlay');
    await page.waitForFunction(()=>+$('kcTime').value>0);
    await page.click('#kcPlay');
    assert.equal(await page.innerText('#kcPlay'),'Play silently');
    await page.click('#kcSound');assert.equal(await page.getAttribute('#kcSound','aria-pressed'),'true');
    for(let i=0;i<4;i++){
      const b=page.locator('[data-key="'+i+'"].kcKey');
      await b.click();assert(await b.evaluate(k=>k.classList.contains('kcLit')));
    }
    await page.click('#kcPlay');await page.waitForTimeout(230);
    await page.locator('#popup').screenshot({path:"build/song-ready.png"});
    await page.click('#kcPlay');await page.click('#kcSound');
    await page.emulateMedia({reducedMotion:'reduce'});
    await page.waitForTimeout(100);await page.click('[data-key="2"].kcKey');
    const bearing=()=>page.locator('.kcSwing').evaluateAll(items=>items.map(v=>v.getAttribute('transform')));
    const still=await bearing();await page.waitForTimeout(100);assert.deepEqual(await bearing(),still);
    await page.evaluate(()=>{
      const v=$('kcTime');v.value=v.max;v.dispatchEvent(new Event('input'));
    });
    const i=await page.getAttribute('#kcJump','data-episode');
    assert(await page.evaluate(i=>rooms[api.episode(i,3)].name===$('kcRoom').textContent,+i));
    await page.click('#kcJump');await page.waitForSelector('#fpTime');
    assert.equal(await page.inputValue('#fpTime'),i);await page.click('#dismiss');
    assert.deepEqual(live,await state());
    const end=await page.evaluate(([start,known])=>{
      if(!api.recall(start))throw Error("Could not rewind");
      openChimes();if(popup.open)throw Error("The future leaked");
      if(!api.recall(known))throw Error("No old song");
      openChimes();return read(181);
    },[start,known]);
    assert.equal(end,num);
    await page.selectOption('#kcDay',{index:await page.locator('#kcDay option').count()-1});
    await page.evaluate(()=>{const v=$('kcTime');v.value=v.max;v.dispatchEvent(new Event('input'))});
    assert.equal(+(await page.getAttribute('#kcJump','data-episode')),num-1);
    await page.click('#dismiss');
    await page.evaluate(()=>{
      api.recall(read(5));
      Object.defineProperty(window,"AudioContext",{value:undefined});
      Object.defineProperty(window,"webkitAudioContext",{value:undefined});
      openChimes();
    });
    assert(await page.isDisabled('#kcSound'));
    await page.click('#kcPlay');await page.waitForFunction(()=>+$('kcTime').value>0);
    await page.click('#dismiss');
    assert.deepEqual(live,await state());assert.deepEqual(errors,[]);
    console.log("Keys in the vent passed. Four keys, consent, silent fallback, reduced motion, WAV, route, old day and no history edits.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
