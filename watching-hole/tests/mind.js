// Check the actual trial reader and its historical boundaries in the offline game.
"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
const keys=require("node:fs").readFileSync("extras/panel-bank/Two-Keys.whs").toString("base64");

(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,viewport:{width:1200,height:900}});
    const errors=[];
    page.setDefaultTimeout(8000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);
    await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()],$("screen").toDataURL()]);
    const [prior,day,count]=await page.evaluate(b64=>{
      const act=c=>{if(api.play(c)!==1)throw Error("Setup failed at "+c)};
      if(!accept(unpack(b64)))throw Error("Opening tape");
      act(712);act(752);openMind();if(popup.open)throw Error("Empty book");
      for(const c of [740,741,742,743,744])act(c);
      if(!read(154))throw Error("Missing shutter");
      openMind();if(popup.open)throw Error("Private book");
      if(!accept(unpack(b64)))throw Error("Reopening tape");
      act(712);act(752);
      const prior=read(4);act(2464);
      const day=read(4);
      for(const c of [713,2464,713,2464,713,2464])act(c);
      drawUI();
      return [prior,day,read(181)];
    },keys);
    const present=await state();
    assert.equal(count,96);
    await page.evaluate(()=>openMind());
    await page.waitForSelector("#popup.mind[open] #mdScale");
    assert.equal(await page.inputValue("#mdTime"),String(count-1));
    const metrics=await page.evaluate(()=>{
      let reversals=0,locked=0,margin=Infinity;
      const e=(j,k)=>api.episode(j,k);
      const number=id=>Number($(id).textContent.replace("−","-"));
      const check=(ok,j,s)=>{if(!ok)throw Error("Decision "+j+" "+s)};
      for(let j=0;j<read(181);j++){
        $("mdTime").value=j;$("mdTime").dispatchEvent(new Event("input"));
        const [a,b]=[e(j,9),e(j,10)];
        margin=Math.min(margin,a-b);
        check(a===number("mdTotalA")&&b===number("mdTotalB"),j,"totals");
        check(a>=b,j,"order");
        for(const [kind,f,yes,no] of [["mdReturn",24,55,56],["mdRain",15,53,54]]){
          $(kind).click();
          const pct=Math.floor(100*(1+e(j,yes))/(2+e(j,yes)+e(j,no)));
          check(pct===e(j,f)&&$("mdChance").textContent===pct+"%",j,"forecast");
        }
        // Independent bounded DP. After k reasons, what is the largest
        // swing B can achieve for a given number of individual adjustments?
        let best=[0];
        for(let k=0;k<8;k++){
          const delta=Math.abs(e(j,30+k)-e(j,40+k)),next=[];
          for(let i=0;i<best.length;i++)for(let n=0;n<=10;n++)
            next[i+n]=Math.max(next[i+n]||0,best[i]+delta*n);
          best=next;
          check(number("mdA"+k)===e(j,30+k)&&number("mdB"+k)===e(j,40+k),j,"component "+k);
        }
        const fewest=best.findIndex(x=>x>10*(a-b));
        if(fewest<0){check($("mdFlip").disabled,j,"false reversal");locked++;continue}
        check(!$("mdFlip").disabled,j,"missed reversal");
        $("mdFlip").click();reversals++;
        const cost=Array.from({length:8},(_,k)=>Math.abs(+$("mdWeight"+k).value-10)).reduce((t,x)=>t+x);
        check(cost===fewest&&number("mdTotalB")>number("mdTotalA"),j,"reversal");
        $("mdReset").click();
        check(a===number("mdTotalA")&&b===number("mdTotalB"),j,"restore");
      }
      return {margin,reversals,locked};
    });
    assert(metrics.reversals>0);
    await page.click("#mdClosest");
    assert.equal(await page.evaluate(()=>{const i=+$("mdTime").value;return api.episode(i,9)-api.episode(i,10)}),metrics.margin);
    await page.locator("#mdWeight0").press("Home");
    assert.equal(await page.inputValue("#mdWeight0"),"0");
    await page.locator("#mdWeight0").press("End");
    assert.equal(await page.inputValue("#mdWeight0"),"20");
    await page.click("#mdReset");
    await page.evaluate(()=>{$('mdTime').value=read(181)-1;$('mdTime').dispatchEvent(new Event("input"))});
    await page.click("#mdReturn");
    await page.click("#mdEarlier");
    assert(+await page.inputValue("#mdTime")<count-1);
    for(const width of [320,390,800,1200]){
      await page.setViewportSize({width,height:900});
      await page.evaluate(()=>{popup.scrollTop=0});
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth),"layout "+width);
      if(width===1200)await page.screenshot({path:"build/balance.png"});
    }
    assert.deepEqual(await state(),present);
    await page.click("#mdBack");
    await page.waitForSelector("#popup[open]:not(.mind)");
    await page.click("#dismiss");
    assert.deepEqual(await state(),present);
    await page.evaluate(t=>{tab="past";seek(t);openMind(1e4)},day);
    assert.equal(await page.inputValue("#mdTime"),"23");
    assert.equal(await page.getAttribute("#mdTime","max"),"23");
    await page.click("#dismiss");
    await page.evaluate(t=>{seek(t);openMind(0)},prior);
    assert(!await page.evaluate(()=>popup.open));
    assert.deepEqual(errors,[]);
    console.log("The balance passed. "+count+" pairs, "+metrics.reversals+" minimum reversals, "+metrics.locked+" locked choices. Forecasts, four widths, keyboard, privacy and recall.");
  }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
