// Read every path offline. Verify both shortest-action witnesses in native play.
"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict");
const script=process.env.GATES_PREVIEW;
const url=require("node:url").pathToFileURL(require("node:path").resolve(script||"The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const p=await browser.newPage({offline:true,viewport:{width:1260,height:900}}),errors=[];
    p.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    p.setDefaultTimeout(8000);await p.goto(url);await p.waitForSelector("#choices button");
    if(script){
      await p.addStyleTag({path:"browser/gates.css"});
      await p.addScriptTag({path:"browser/gates.js"});
      await p.evaluate(()=>openGates());
    }else await p.click("#gates");
    const inspect=()=>p.evaluate(()=>{
      const digest=api.digest(),turn=read(4);
      const sel=$("waySection"),names=[...sel.options].map(o=>o.value);
      for(const key of names){
        sel.value=key;sel.onchange();
        const pane=document.querySelector(".wayDetail");
        if(pane.dataset.key!==key||/undefined|NaN|32 \/ 16|Infinity/.test(pane.textContent))throw Error(key+" · "+pane.textContent);
        if(popup.scrollWidth>popup.clientWidth+1)throw Error("Overflow at "+innerWidth+" on "+key);
      }
      if(turn!==read(4)||api.digest()!==digest)throw Error("Inspecting changed story");
      return names;
    });
    assert.match(await p.innerText("#wayBox"),/35 actions/i);
    assert.doesNotMatch(await p.innerText("#wayBox"),/Close wheel 4/);
    assert.deepEqual(await inspect(),["start","bell"]);
    await p.click("#way-start");
    await p.click("#wayStep");await p.waitForFunction(()=>read(4)===1);
    assert.equal(await p.evaluate(()=>read(4)),1);
    const n=await p.evaluate(()=>{
      api.new_game();
      const play=c=>{if(api.play(c)!==1)throw Error("Refused "+c)};
      const opening=waysAhead.opening();opening.forEach(play);
      play(532);openGates();if(!f(2048)||popup.open)throw Error("Shutter privacy");
      play(534);[570,571,1030,572].forEach(play);
      Array.from(String(read(53)),x=>572+Number(x)).forEach(play);
      [576,577,578,579,1030,581,582,583,584,585,586].forEach(play);
      if(read(57)!==4)throw Error("Missing bridge");
      const b=waysAhead.bridges();
      for(let i=0;i<b.length;i++){
        if(waysAhead.bridges().length!==b.length-i)throw Error("Bad bridge distance");
        openGates("bridges");
        if(/undefined/.test(body.textContent))throw Error(body.textContent);
        popup.close();play(b[i]);
      }
      if(read(57)!==5)throw Error("Missing dial");
      openGates();
      return [opening.length,b.length];
    });
    assert.equal(n[0],35);assert((await inspect()).includes("bridges"));
    for(const phase of ["ferry","table","hours","mouse"]){
      await p.evaluate(phase=>{
        popup.close();
        if(!accept(unpack(phase==="table"?tableTapes[0]:ferryTapes[1])))throw Error("Bad tape");
        const steps={table:[645,646,647,648,649],hours:[712],mouse:[712,752,761,802,806,6784],ferry:[]};
        for(const c of steps[phase])if(api.play(c)!==1)throw Error("Refused "+c);
        openGates();
      },phase);
      for(const width of [1260,768,390,320]){
        await p.setViewportSize({width,height:840});
        const names=await inspect();assert(names.includes(phase),phase+" missing in "+names);
      }
    }
    await p.evaluate(()=>{popup.close();tab="past";api.recall(0);openGates()});
    assert.deepEqual(await inspect(),["start","bell"]);
    assert.equal(await p.locator("#wayStep,#wayRoom").count(),0);
    // Every district can be solved from street level. Letting the planner
    // consider the lower mouths must never cost an extra passage.
    await p.evaluate(()=>{
      popup.close();tab="scene";
      const play=c=>{if(api.play(c)!==1)throw Error("Refused "+c)};
      for(const deep of [false,true]){
        api.new_game();waysAhead.opening().forEach(play);play(532);play(534);deepPost=deep;
        for(let d=0;d<16;d++){
          const plan=waysAhead.pickup(d,true,deep);
          if(plan.moves>waysAhead.pickup(d,true,false).moves)throw Error("Longer with both routes");
          if(plan.stops.length!==4)throw Error("Wrong stop count");
          const walk=to=>{
            const commands=route(read(0),to).slice(1).map(walking);
            commands.forEach(play);
            if(read(0)!==to)throw Error("Unreachable "+to);
            return commands.length;
          };
          let cost=0;
          for(let n=0;n<4;n++){
            const id=plan.stops[n];
            cost+=walk(id);
            if(n<3)play(id<512?675:544);
          }
          if(cost!==plan.moves)throw Error("Wrong passage count");
          const base=read(0)<512?675:544;
          const code=orderFor(d).map(k=>read(41,3*d+k));
          play(base+code[0]);play(base+(code[1]%3+1));
          if(read(44,d)!==0||waysAhead.pickup(d,true,deep).moves)throw Error("Wrong dial recovery");
          code.forEach(x=>play(base+x));
          if(!read(45,d))throw Error("Desk failed");
        }
        if(read(40)!==16)throw Error("Letter count");
      }
    });
    assert.deepEqual(errors,[]);
    console.log("Ways forward passed offline. Opening and bridge routes",n);
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
