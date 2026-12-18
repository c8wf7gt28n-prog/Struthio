/* Compare all three route objectives against an independent relaxation
 * solver, then check the real journal, including night passage commands. */
const {chromium}=require("playwright"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,viewport:{width:1250,height:860}});
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    page.setDefaultTimeout(10000);await page.goto(url);await page.waitForSelector("#choices button");
    const tape=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()]]);
    const endpoints=()=>page.evaluate(()=>["From","To"].map(k=>+$("path"+k).dataset.room));
    const leave=()=>page.keyboard.press("Escape");
    assert(await page.evaluate(()=>{openRoute();return !popup.open&&!watershedPaths(0,1).length}));
    await page.click("#files");await page.getByText("The Watershed",{exact:true}).click();
    await page.getByText("Continue",{exact:true}).click();await page.waitForSelector("#worldRoute");
    const initial=await tape();
    const count=await page.evaluate(()=>{
      const water=rooms.map(r=>read(241,r.id));
      const graph=adj.map((a,i)=>a.filter(j=>api.street(i,j,1)===1)
        .map(j=>({j,dm:api.street(i,j,0),pts:api.street(i,j,4)})));
      function solve(a,b,kind,max=Infinity){
        const costs=Array(rooms.length).fill(Infinity);
        costs[a]=kind==="depth"?water[a]:0;
        const queue=[a];
        for(const i of queue)for(const e of graph[i]){
          if(water[e.j]>max)continue;
          const c=kind==="depth"?Math.max(costs[i],water[e.j]):costs[i]+e[kind];
          if(c<costs[e.j]){costs[e.j]=c;queue.push(e.j)}
        }
        return costs[b];
      }
      function check(ok,msg){if(!ok)throw Error(msg)}
      const pairs=[[0,13],[0,2047],[0,0],[3,14],[15,11],[511,512],[2047,1735],[513,1000]];
      for(let d=0;d<16;d++)pairs.push([16+31*d,607+96*(15-d)],[512+96*d,(d*7+3)%16]);
      for(const [a,b] of pairs){
        const all=watershedPaths(a,b),depth=solve(a,b,"depth");
        check(all.length===3,"No result");
        all.forEach((path,k)=>{
          check(path[0].room===a&&path.at(-1).room===b,"Endpoints");
          check(new Set(path.map(s=>s.room)).size===path.length,"Cycle");
          let dm=0,pts=0,wet=0,up=0,down=0,bridges=0;
          for(let n=0;n<path.length;n++){
            const s=path[n],r=s.room;
            wet=Math.max(wet,water[r]);
            if(n){
              const p=path[n-1].room,edge=graph[p].find(t=>t.j===r);
              check(edge,"Locked or missing edge");
              dm+=edge.dm;pts+=edge.pts;
              const dz=read(235,r)-read(235,p);
              up+=Math.max(0,dz);down+=Math.max(0,-dz);bridges+=api.street(p,r,2);
            }
            check(dm===s.distance&&pts===s.effort&&up===s.climb&&down===s.descent&&bridges===s.bridges&&wet===s.peak,"Totals");
          }
          check(k===0?dm===solve(a,b,"dm"):k===1?pts===solve(a,b,"pts"):
            wet===depth&&dm===solve(a,b,"dm",depth),"Suboptimal "+a+" to "+b+" mode "+k);
        });
      }
      return pairs.length;
    });
    await page.click("#worldRoute");assert.deepEqual(await endpoints(),[0,13]);
    await page.evaluate(()=>document.fonts.ready);
    for(const width of [1250,970,810,780,390,320]){
      await page.setViewportSize({width,height:855});
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth&&$("pathProfile").clientWidth>250&&
        $("pathSteps").clientHeight>140),"Layout at "+width);
    }
    const totals=new Set();
    for(const metric of ["Water","Effort","Distance"]){
      await page.click("#path"+metric);totals.add(await page.textContent("#pathTotals"));
    }
    assert.equal(totals.size,3,"The initial survey should offer three distinct routes");
    await page.click("#pathSwap");assert.deepEqual(await endpoints(),[13,0]);assert(await page.isHidden("#pathWalk"));
    await page.click("#pathHere");assert.deepEqual(await endpoints(),[0,0]);assert(await page.isDisabled("#pathWalk"));
    await page.click("#pathTo");assert.equal(await page.locator("#pathToOptions [role=option]").count(),2048);
    await page.fill("#pathTo","n16-96");await page.keyboard.press("Enter");
    await page.click("#pathFrom");await page.fill("#pathFrom","N13-72");
    await page.locator("#pathFromOptions [data-room]").first().click();assert.deepEqual(await endpoints(),[1735,2047]);
    await page.click("#pathTo");await page.fill("#pathTo","unknown room");await leave();
    assert.deepEqual(await endpoints(),[1735,2047]);assert(await page.isVisible("#pathProfile"));
    await page.locator("#pathProfile").focus();await page.keyboard.press("End");
    assert((await page.textContent("#pathSlip")).includes("N16-96"));
    await page.locator("#pathProfile").click({position:{x:10,y:44}});
    assert((await page.textContent("#pathSlip")).includes("N13-72"));
    await page.locator("#pathSteps button").nth(1).click();
    assert.equal(await page.getAttribute("#pathProfile","aria-valuenow"),"1");
    await leave();assert.deepEqual(await tape(),initial);
    await page.setViewportSize({width:1250,height:860});
    await page.evaluate(()=>openRoute(512));
    const walked=await page.evaluate(()=>{
      const moves=[];
      for(let i=0;i<10&&!$("pathWalk").disabled;i++){
        const room=+$("pathSteps").children[1].dataset.room,turn=read(4),minute=read(3);
        $("pathWalk").click();
        const command=read(20,turn+1);
        if(read(3)!==minute+7||read(4)!==turn+1||read(5)!==turn+1||read(0)!==room||
          command!==(room<512?room:46080+room-512))throw Error("Movement mismatch");
        moves.push(room);
      }
      return moves;
    });
    assert(walked.length>=2&&walked.at(-1)===512);await leave();
    const latest=await tape();
    await page.evaluate(t=>{if(!api.recall(t))throw Error("Recall");openRoute(512)},initial[0]);
    assert(await page.isDisabled("#pathWalk"));await page.click("#pathWater");await leave();
    const earlier=await tape();assert.equal(earlier[0],initial[0]);assert.equal(earlier[2],initial[2]);assert.deepEqual(earlier[3],latest[3]);
    assert(await page.evaluate(t=>{api.recall(t-1);openRoute();return !popup.open},initial[0]));
    await page.evaluate(()=>{api.recall(read(5));openRoute(0)});
    await page.click("#pathCity");await page.waitForSelector("#cityCanvas");await leave();
    assert.deepEqual(await tape(),latest);assert.deepEqual(errors,[]);
    console.log("Walking routes passed. "+count+" endpoint pairs, three objectives, six widths, search, profile, atlas, live steps, history and survey privacy.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
