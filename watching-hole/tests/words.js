"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs");
const {pathToFileURL}=require("node:url");
const {chromium}=require("playwright");
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  const errors=[];
  try {
    const page=await browser.newPage({viewport:{width:1280,height:850},offline:true,acceptDownloads:true});
    page.setDefaultTimeout(6000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    const click=s=>page.locator(s).first().click();
    const shot=async name=>{
      await page.evaluate(()=>document.fonts.ready);
      await page.mouse.move(0,0);
      await page.screenshot({path:"build/"+name+".png",fullPage:true});
    };
    const size=width=>page.setViewportSize({width,height:844});
    const visit=s=>page.goto(pathToFileURL(s+".html").href);
    const select=async s=>page.locator("#jump").selectOption(s);
    await visit("Kasandras-Word-Book");
    await page.locator("#detail h2").waitFor();
    assert.equal(await page.locator("#list button").count(),246);
    assert.equal(await page.locator("h2").innerText(),"fold");
    await shot("dictionary");
    assert.equal(await page.locator("details").count(),3);
    await click("#margine13 summary");
    assert.match(await page.locator("#margine13").innerText(),/six buttons/);
    const search=q=>page.locator("#search").fill(q);
    await search("ground");
    assert.equal(await page.locator("h2").innerText(),"grind");
    await search("shutters-nonsense");
    assert.equal(await page.locator("h2").innerText(),"No matches");
    await click(".nothing button");
    await click("#order");
    const sortedTerms=await page.locator("#list button").evaluateAll(nodes=>nodes.map(b=>b.firstChild.textContent));
    assert.deepEqual(sortedTerms,[...sortedTerms].sort((a,b)=>a.localeCompare(b,"en")));
    await page.locator("#area").selectOption("d");
    assert.equal(await page.locator("#list button").count(),32);
    await page.locator("#area").selectOption("n");
    assert.equal(await page.locator("#list button").count(),96);
    await page.locator("#area").selectOption("f");
    assert.equal(await page.locator("#list button").count(),12);
    assert.equal(await page.locator("#area option:checked").innerText(),"The Night Ferry");
    await click('#list [data-id="f02a"]');
    assert.equal(await page.locator("h2").innerText(),"handkerchief");
    assert.match(await page.locator("#place").innerText(),/Weir Gardens/i);
    const ferryPictures=await page.evaluate(()=>new Set(
      Object.entries(places).filter(([k])=>k[0]==="f").map(([,p])=>pictures[p.art])).size);
    assert.equal(ferryPictures,6);
    await click(".actions button:last-child");
    assert.equal(await page.locator("#jump").inputValue(),"f02");
    assert.match(await page.locator(".preview").innerText(),/I can hem the wet square/);
    await page.locator("#area").selectOption("f");
    assert.equal(await page.locator("#jump option").count(),6);
    await page.locator("#area").selectOption("t");
    assert.equal(await page.locator("#jump option").count(),5);
    assert.equal(await page.locator("#area option:checked").innerText(),"The Fourth Place");
    await click("[data-mode=word]");
    await page.locator("#area").selectOption("t");
    assert.equal(await page.locator("#list button").count(),10);
    const tablePictures=await page.evaluate(()=>new Set(
      Object.entries(places).filter(([k])=>k[0]==="t").map(([,p])=>pictures[p.art])).size);
    assert.equal(tablePictures,5);
    await click('#list [data-id="t03a"]');
    assert.equal(await page.locator("h2").innerText(),"boat");
    await shot("word-boat");
    await click(".actions button:last-child");
    assert.equal(await page.locator("h2").innerText(),"fare");
    assert.match(await page.locator("#margint03a[open]").innerText(),/against my nail/);
    await click("#margint03a button");
    assert.equal(await page.locator("h2").innerText(),"boat");
    await page.locator("#area").selectOption("b");
    assert.equal(await page.locator("#list button").count(),12);
    assert.equal(await page.locator("#area option:checked").innerText(),"The Deep End");
    await click('#list [data-id="b01a"]');
    assert.equal(await page.locator("h2").innerText(),"eyelet");
    const print=()=>page.locator("figure img").getAttribute("src");
    const full=await print();
    await click("figure button:last-child");
    assert.notEqual(await print(),full);
    assert.match(await page.locator("figcaption").innerText(),/empty bath/i);
    await click("figure button:first-child");
    assert.equal(await print(),full);
    await click("#marginb02a summary");
    assert.match(await page.locator("#marginb02a").innerText(),/pin against/);
    await click('#list [data-id="b04a"]');
    await click(".readpaper");
    assert.match(await page.locator(".document").innerText(),/Both claims/);
    await click("[data-mode=word]");
    await page.locator("#area").selectOption("h");
    assert.equal(await page.locator("#list button").count(),8);
    await click('#list [data-id="h04a"]');
    assert.equal(await page.locator("figure button").count(),3);
    assert.equal(await page.evaluate(()=>{
      const seen=new Set();
      for(const x of entries.filter(e=>"bhvg".includes(e.place[0]))){
        go("word",x.id);
        seen.add(document.querySelector("figure img").src);
        for(const button of document.querySelectorAll("figure button")){
          button.click();
          seen.add(document.querySelector("figure img").src);
        }
      }
      return seen.size;
    }),40);
    await page.locator("#area").selectOption("v");
    assert.equal(await page.locator("#list button").count(),8);
    await click('#list [data-id="v03a"]');
    await click(".readpaper");
    assert.match(await page.locator(".document").innerText(),/return of the screw holes/);
    await click("[data-mode=word]");
    await page.locator("#area").selectOption("g");
    assert.equal(await page.locator("#list button").count(),8);
    await click('#list [data-id="g03a"]');
    assert.equal(await page.locator("figure button").count(),6);
    await click("figure button:nth-child(4)");
    assert.match(await page.locator("figure img").getAttribute("alt"),/white blossom/);
    await click(".readpaper");
    assert.match(await page.locator(".document").innerText(),/infants’ room/);
    await click("[data-mode=word]");
    await search("third one very slowly");
    assert.equal(await page.locator("h2").innerText(),"pear");
    assert.equal(await page.locator("#echosplit[open]").count(),1);
    await click(".actions button:last-child");
    assert.match(await page.locator("#marging04a[open]").innerText(),/one pear/);
    await click("[data-mode=paper]");
    assert.equal(await page.locator("#list button").count(),36);
    await search("spoon");
    assert.ok(await page.locator("#list button").count()>=4);
    await search("");await size(390);await select("r12");
    assert.match(await page.locator(".document").innerText(),/her own buttons/);
    await shot("found-paper");
    await click("#nightTab");
    assert.equal(await page.locator("#jump option").count(),16);
    await select("l16");
    assert.match(await page.locator("#place").innerText(),/N16/i);
    assert.ok((await page.locator(".reply p").first().innerText()).length>40);
    assert.equal(await page.locator(".decklinks button").count(),6);
    await page.locator(".decklinks button").last().click();
    assert.equal(await page.locator("#jump").inputValue(),"n48b");
    await click(".readpaper");assert.equal(await page.locator("#jump").inputValue(),"l16");
    await size(1280);await page.waitForFunction(()=>$("list").scrollTop>0);
    await shot("night-post");
    await size(390);
    await click("[data-mode=build]");
    assert.equal(await page.locator("#jump option").count(),115);
    await select("r00");await click(".solid");
    await click(".buildline .textbtn:first-of-type");await click(".solid");
    assert.equal(await page.locator(".saved p").count(),2);
    await click("button.edit");
    await page.locator(".editor").fill("one ".repeat(15));
    assert.ok(await page.locator(".solid").isDisabled());
    await page.locator(".editor").fill("I left the lamp by the door.");
    await click(".solid");await click("button.edit");
    const [file]=await Promise.all([page.waitForEvent("download"),click(".saved .textbtn")]);
    assert.equal(file.suggestedFilename(),"Kasandras-lines.txt");
    const lines=fs.readFileSync(await file.path(),"utf8");
    assert.match(lines,/I left the lamp by the door/);
    assert.match(lines,/I can fold the blanket/);assert.match(lines,/deserves the soft bit/);
    await click(".saved .smallrow:last-child button");await click(".saved .smallrow:last-child button");
    await click(".saved .smallrow:last-child button");
    await select("d02");await click(".options button:nth-child(2)");
    assert.match(await page.locator(".preview").innerText(),/I wrung/);await shot("builder");
    const ok=await page.evaluate(async()=>{
      const unique=new Set();
      for(const row of Array.from(rows)){
        show(row.id);
        for(let n=0;n<54;n++){
          const s=document.querySelector(".preview").textContent;
          if(s.split(/\s+/).length>14)throw Error(s);
          unique.add(s);document.querySelector(".buildline .textbtn:first-of-type").click();
        }
      }
      for(const s of pictures){
        const img=new Image();img.src="data:image/png;base64,"+s;await img.decode();
        if(img.naturalWidth!==800)throw Error("Bad plate");
      }
      return unique.size;
    });
    assert.equal(ok,6210);
    for(const width of [320,390,720,830,1280]){
      await size(width);
      const failures=await page.evaluate(async()=>{
        await document.fonts.ready;const bad=[];
        for(const kind of ["word","build","paper","read"]){
          go(kind);
          for(const row of rows){
            show(row.id);
            if(document.documentElement.scrollWidth>innerWidth||$("page").scrollWidth>$("page").clientWidth)bad.push(row.id);
          }
        }
        return bad;
      });
      assert.deepEqual(failures,[],"overflow "+width+" "+failures.join(","));
    }
    // Exercise the reader in a historical and current state with the
    // exact same starting ID, independent of the game's UI integration.
    await size(390);
    const standalone=fs.readFileSync("Kasandras-Word-Book.html","utf8");
    for(const delivered of [false,true]){
      await page.goto("about:blank");
      const ids="r00,n46,n47,n48"+(delivered?",l16":"");
      await page.setContent(standalone.replace('data-access="" data-start=""',
        'data-access="'+ids+'" data-start="l16"'));
      assert.equal(await page.locator(".reply").count(),delivered?1:0);
      await click("[data-mode=paper]");
      assert.equal(await page.locator("#jump option").count(),delivered?2:1);
      assert.equal(await page.locator("#nightTab").isVisible(),delivered);
      await click("[data-mode=word]");
      assert.equal(await page.locator("#jump option").count(),8);
      await select("n48b");
      assert.equal(await page.locator(".readpaper").count(),delivered?1:0);
    }
    // The three sound pairs can arrive in any order. Missing pairs must
    // stay out of the index, its filters and the sentence builder.
    await page.goto("about:blank");
    await page.setContent(standalone.replace('data-access="" data-start=""',
      'data-access="r00,f00,f03" data-start="f03a"'));
    assert.equal(await page.locator("#detail h2").innerText(),"rope");
    await page.locator("#area").selectOption("f");
    const idsShown=()=>page.locator("#jump option").evaluateAll(nodes=>nodes.map(n=>n.value));
    assert.deepEqual(await idsShown(),["f00a","f00b","f03a","f03b"]);
    assert.equal(await page.locator('#area option[value="f02"]').count(),0);
    await click("[data-mode=build]");
    await page.locator("#area").selectOption("f");
    assert.deepEqual(await idsShown(),["f00","f03"]);
    // The margins are visible only when both entries have been found.
    await page.goto("about:blank");
    await page.setContent(standalone.replace('data-access="" data-start=""',
      'data-access="r00,f00,t00,t03" data-start="f00a"'));
    assert.equal(await page.locator("#margint03a").count(),1);
    await select("r00a");
    assert.equal(await page.locator("#margint01a").count(),0);
    await select("t00a");
    assert.doesNotMatch(await page.locator(".actions").innerText(),/chair/);
    await page.locator("#area").selectOption("t");
    assert.deepEqual(await idsShown(),["t00a","t00b","t03a","t03b"]);
    // A print alone cannot disclose the empty bath, the booth or the tea.
    await page.goto("about:blank");
    await page.setContent(standalone.replace('data-access="" data-start=""',
      'data-access="r00,r04,b01,h01" data-start="b01a"'));
    assert.equal(await page.locator("figure button,#marginb02a").count(),0);
    await select("h01a");
    assert.equal(await page.locator("figure button,#marginh02a").count(),0);
    await click("[data-mode=paper]");
    assert.deepEqual(await idsShown(),["r00","r04"]);
    // In the first growth stage, neither text search nor comparison buttons
    // can reveal the flowers, the visitor or the fruit.
    await page.goto("about:blank");
    await page.setContent(standalone.replace('data-access="" data-start=""',
      'data-access="r00,g01,g03,~buried" data-start="g03a"'));
    assert.deepEqual(await page.locator("figure button").allTextContents(),["Soil","Sprout"]);
    assert.equal(await page.locator("#echobloom,#echomoth").count(),0);
    await search("third one very slowly");
    assert.equal(await page.locator("h2").innerText(),"No matches");
    await visit("The-Watching-Hole");
    await page.locator("#words:enabled").waitFor();
    const desk=page.frameLocator("iframe"),bookRows=()=>desk.locator("#jump option").count();
    const openBook=async()=>{
      await click("#words");await desk.locator("#detail h2").waitFor();
    };
    const close=async()=>{await click("#dismiss");await page.locator("iframe").waitFor({state:"detached"})};
    const check=()=>page.evaluate(()=>[api.digest(),read(4),read(5),read(3)]);
    const before=await check();
    await openBook();assert.equal(await bookRows(),2);
    // Test the compact in-game art path against the original engine bits.
    // This checks bit order and both inks at full resolution in Chromium.
    assert.equal(await desk.locator("figure img").evaluate(async img=>{
      await img.decode();
      const canvas=document.createElement("canvas");
      canvas.width=800;canvas.height=480;
      const ctx=canvas.getContext("2d");
      ctx.drawImage(img,0,0);
      const rgba=ctx.getImageData(0,0,800,480).data,bytes=window.frameElement.wordPlate(1);
      for(let i=0,j=0;i<800*480;i++,j+=4){
        const ink=bytes[i>>3]&(128>>(i&7));
        if(rgba[j]!== (ink?31:243)||rgba[j+1]!== (ink?33:237)||rgba[j+2]!== (ink?29:220)||rgba[j+3]!==255)return false;
      }
      return true;
    }),true);
    assert.equal(await desk.locator("details").count(),0);
    await desk.locator("[data-mode=paper]").click();
    assert.equal(await bookRows(),1);await desk.locator("[data-mode=build]").click();
    assert.equal(await bookRows(),1);await close();assert.deepEqual(await check(),before);
    await click("[data-tab=bell]");await page.getByRole("button",{name:"Leave for 8 hours",exact:true}).click();
    await openBook();assert.equal(await bookRows(),9);
    assert.equal(await desk.locator("h2").innerText(),"bell");await shot("night-words");
    await desk.locator("#jump").selectOption("r00b");
    assert.equal(await desk.locator("details").count(),1);
    await close();
    await page.getByRole("button",{name:"Knock three times",exact:true}).click();
    await openBook();assert.equal(await bookRows(),10);
    assert.equal(await desk.locator("h2").innerText(),"answer");
    await desk.locator(".actions button").last().click();
    assert.match(await desk.locator("details[open]").innerText(),/small sea/);
    await close();const present=await check();
    await page.evaluate(()=>{api.recall(0);tab="past";drawUI()});
    await page.keyboard.press("w");await desk.locator("#detail h2").waitFor();
    assert.equal(await bookRows(),2);
    await desk.locator("#search").fill("bell");
    assert.equal(await desk.locator("h2").innerText(),"No matches");await close();
    await page.evaluate(()=>{api.recall(read(5));tab="scene";drawUI()});
    assert.deepEqual(await check(),present);
    await size(1152);
    const available=await page.evaluate(()=>{
      const play=cmd=>{if(!api.play(cmd))throw Error("Rejected "+cmd)};
      const script=[535,531,8,3,522,8,1,526,8,0,531,2,4,10,529,9,531,15,531,11,5,531,12,531,13,531,6,531,14,7,537,542,14,6,5,11,15,0,533];
      script.forEach(play);drawUI();return [...wordAccess().ids];
    });
    assert.ok(available.includes("e05")&&available.includes("e04")&&available.includes("e12"));
    assert.ok(await page.locator("#words").isDisabled());
    await page.evaluate(()=>{api.play(534);api.play(534);drawUI()});
    await openBook();assert.equal(await desk.locator("#margine13").count(),1);
    await close();
    const tour=fs.readFileSync("extras/panel-bank/tour.whs").toString("base64");
    const ids=await page.evaluate(s=>{
      if(!accept(unpack(s)))throw Error("Bad sample");
      drawUI();return [...wordAccess().ids];
    },tour);
    assert.equal(ids.filter(x=>x[0]==="d").length,16);
    assert.ok(ids.includes("e14")&&ids.includes("e15"));
    const all=new Set([...ids,...available]);
    assert.equal(all.size,48);
    await openBook();await desk.locator("[data-mode=build]").click();assert.equal(await bookRows(),32);
    await close();
    // Check the live word grants against a version 7 starting tape. Place
    // Ten's boat first and rewind a single turn to hide it and its margin.
    const supper=fs.readFileSync("extras/panel-bank/Supper.whs").toString("base64");
    const sequence=await page.evaluate(tape=>{
      if(!accept(unpack(tape)))throw Error("Bad supper sample");
      const play=c=>{if(api.play(c)!==1)throw Error("Rejected "+c)};
      const ids=()=>[...wordAccess().ids].filter(id=>id.startsWith("t")).sort();
      const result=[ids()];
      [645,646,647,648].forEach(play);
      result.push(ids());
      const owners=[0,1,2,3].map(j=>read(84,j));
      for(const i of [2,0,3,1]){
        play(649+i);play(653+owners.indexOf(i));result.push(ids());
        if(i===2){
          api.recall(read(4)-1);result.push(ids());api.recall(read(5));
        }
        if(i!==1)play(648);
      }
      drawUI();return result;
    },supper);
    assert.deepEqual(sequence,[[],["t00"],["t00","t03"],["t00"],
      ["t00","t01","t03"],["t00","t01","t03","t04"],["t00","t01","t02","t03","t04"]]);
    await openBook();
    await desk.locator("#area").selectOption("t");
    assert.equal(await bookRows(),10);
    await close();
    // Record a real drain, both choices, a crossing, an exchange and lamp duty.
    // Reopening the shortcut removes the refill entry only for the selected turn.
    const keys=fs.readFileSync("extras/panel-bank/Two-Keys.whs").toString("base64");
    const deep=await page.evaluate(tape=>{
      if(!accept(unpack(tape)))throw Error("Bad bath sample");
      function run(...steps){
        for(const n of steps)if(api.play(n)!==1)throw Error("Rejected "+n);
        const {ids,count}=wordAccess(),unlocks=[...ids].filter(k=>/^[bh]/.test(k));
        return [unlocks.join(","),count];
      }
      const begin=run(2,4,696,699),shoe=run(700),held=run(670),t=read(4);
      const drain=run(701),glass=run(667,668,702,666,669,703);
      const dry=run(705),full=run(704),again=run(705),pass=run(707,707),swap=run(671);
      const before=run(708,1030),job=run(1084);
      api.recall(t);const earlier=run();api.recall(read(5));const now=run();drawUI();
      return {begin,shoe,held,drain,glass,dry,full,again,pass,swap,before,job,earlier,now};
    },keys);
    assert.equal(deep.begin[0],"");
    assert.deepEqual(deep.shoe,["b01",deep.begin[1]+2]);
    assert.deepEqual(deep.held,["b01,h01",deep.begin[1]+4]);
    assert.deepEqual(deep.drain,["b01,b02,h01",deep.begin[1]+6]);
    assert.equal(deep.glass[0],"b01,b02,b03,b04,h01");
    assert.equal(deep.dry[0],"b01,b02,b03,b04,b05,h01");
    assert.deepEqual(deep.full,["b01,b02,b03,b04,b05,b06,h01",deep.dry[1]+2]);
    assert.deepEqual(deep.again,deep.full);assert.deepEqual(deep.earlier,deep.held);
    assert.equal(deep.pass[0],"b01,b02,b03,b04,b05,b06,h01,h03");
    assert.equal(deep.swap[0],"b01,b02,b03,b04,b05,b06,h01,h02,h03");
    assert.equal(deep.before[0],deep.swap[0]);
    assert.equal(deep.job[0],deep.swap[0]+",h04");
    assert.deepEqual(deep.job,deep.now);
    await size(390);await openBook();assert.equal(await bookRows(),deep.now[1]);
    await desk.locator("#jump").selectOption("b01a");
    assert.equal(await desk.locator("figure button").count(),2);
    await desk.locator("#area").selectOption("b");assert.equal(await bookRows(),12);
    await desk.locator("#jump").selectOption("b04a");
    await desk.locator(".readpaper").click();
    assert.match(await desk.locator(".document").innerText(),/Both claims/);
    await close();
    // The visitor and orchard have both paired words and zero-count marks.
    // Test against live turns, then reread history from before the marks.
    const cup=await page.evaluate(tape=>{
      if(!accept(unpack(tape)))throw Error("Bad cup sample");
      const act=c=>{if(api.play(c)!==1)throw Error("Visit step "+c)};
      act(712);
      const begin=wordAccess().count;
      act(740);const door=read(4);act(741);act(742);act(743);
      const trace=wordAccess().count;
      act(744);const shutter=read(4);
      openBook();if(popup.open)throw Error("Private turn exposed");
      act(746);act(748);const offered=read(4);
      const one=wordAccess().count;
      [751,740,741,742,743,744,745,746,748].forEach(act);
      drawUI();return {door,shutter,offered,begin,trace,one,two:wordAccess().count};
    },keys);
    assert.equal(cup.trace,cup.begin+4);assert.equal(cup.one,cup.begin+8);
    assert.equal(cup.two,cup.one);
    await openBook();assert.equal(await bookRows(),cup.two);
    const choose=id=>desk.locator("#jump").selectOption(id);
    await choose("v04a");
    assert.equal(await desk.locator("#echorecognize").count(),1);
    await choose("v03b");assert.equal(await desk.locator("#echointruded").count(),1);
    await close();
    const seek=turn=>page.evaluate(t=>{api.recall(t);tab="past";drawUI()},turn);
    await seek(cup.offered);await openBook();await choose("v04a");
    assert.equal(await desk.locator("#echorecognize").count(),0);
    await choose("v03b");assert.equal(await desk.locator("#echointruded").count(),0);
    await choose("v03a");assert.equal(await desk.locator("#echoquiet").count(),1);
    await close();await seek(cup.shutter);assert.ok(await page.locator("#words").isDisabled());
    await seek(cup.door);await openBook();await choose("v01a");
    assert.deepEqual(await desk.locator("figure button").allTextContents(),["Before","Door"]);
    assert.equal(await desk.locator("#echotrace").count(),0);
    await close();
    const orchard=await page.evaluate(tape=>{
      if(!accept(unpack(tape)))throw Error("Bad orchard sample");
      const act=c=>{if(api.play(c)!==1)throw Error("Orchard step "+c)};
      [712,2,4,140].forEach(act);
      const start=wordAccess().count;
      [722,723].forEach(act);const planted=read(4);
      [717,715,724,734].forEach(act);
      for(let i=0;i<256&&!api.allowed(726);i++)act(api.allowed(725)?725:713);
      act(726);tab="scene";drawUI();
      const {count,ids}=wordAccess();
      return {start,planted,count,visitor:ids.has("v01"),garden:[...ids].filter(k=>k[0]==="g")};
    },keys);
    // Eight can visit the empty room while the tree grows.
    assert.deepEqual(orchard.garden,["g01","g02","g03","g04"]);
    assert.equal(orchard.count,orchard.start+8+(orchard.visitor?2:0));
    await openBook();assert.equal(await bookRows(),orchard.count);await choose("g03a");
    assert.deepEqual(await desk.locator("figure button").allTextContents(),["Soil","Sprout","Sapling","Blossom","Moth","Pear"]);
    await desk.locator("figure button").last().click();
    assert.match(await desk.locator("figure img").getAttribute("alt"),/smiling face/);
    await choose("g04a");assert.equal(await desk.locator("#echosplit").count(),0);
    await close();await seek(orchard.planted);await openBook();await choose("g01b");
    assert.equal(await desk.locator("#echoburied").count(),1);
    assert.deepEqual(await desk.locator("figure button").allTextContents(),["Pips","Soil"]);
    await close();assert.deepEqual(errors,[]);
    console.log("Word book passed offline. 246 words, 36 papers including 16 letters, 39 margins, nine history notes, 6,210 distinct lines, 40 comparison pictures, five widths, export, ferry and supper entries, staged bell, recall, shutter and the 48 original unlocks across runs.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
