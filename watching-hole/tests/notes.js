/* Notes on the glass. Her record of you reads the selected turn: live in
 * Coat, at the cursor in History, and nothing while she is private. Every
 * line is checked against an independent reading of the same readouts. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict"),{chromium}=require("playwright");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
const bank=name=>fs.readFileSync("extras/panel-bank/"+name+".whs").toString("base64");
const L={
  none:"Nobody has knocked yet.",knock:"You knocked. I haven’t seen the glint above the lamp yet.",
  look:"I saw the glint above the lamp. You haven’t knocked yet.",
  knockFirst:"You knocked before I ever saw the glint above the lamp.",lookFirst:"I saw the glint above the lamp before you ever knocked.",
  cloth:"At 02:14 I turned my back. You drew the cloth.",night:"At 02:14 I turned my back. You looked.",
  caught:"I caught you at the glass above the lamp.",
  answered:"I rang the bell. You answered.",ringing:"I rang the bell. No answer yet.",
  gave:"I asked to close the glass myself. You let me.",watched:"I asked to close the glass myself. You asked for one last look.",
  alone:"You leave the slats alone.",sometimes:"You don’t always leave the slats alone.",slats:"You knock on the slats.",
  knockNow:"I know your knock now.",hand:"I know your hand on the glass now.",
  soon:"When you go, I expect you back within the hour.",late:"When you go, I don’t expect you back within the hour.",
  unsure:"When you go, I can’t tell if you’ll be back within the hour.",
  echo:"Perhaps you’re my own knock coming back.",clock:"Perhaps you’re only a clock.",
  passing:"Perhaps you’re only passing through.",witness:"Perhaps you remember what I forget."
};
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const p=await browser.newPage({offline:true,viewport:{width:1360,height:920}}),errors=[];
    p.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    p.setDefaultTimeout(10000);
    await p.goto(url);await p.waitForSelector("#choices button");
    const button=s=>p.getByRole("button",{name:s,exact:true}).click();
    const tab=name=>p.click('[data-tab="'+name+'"]');
    const cmd=async c=>{
      const n=await p.evaluate(()=>read(5));
      await p.locator('#choices [data-cmd="'+c+'"]').first().click();
      assert.equal(await p.evaluate(()=>read(5)),n+1,"Step "+c);
    };
    const run=(...list)=>p.evaluate(list=>{for(const c of list)if(api.play(c)!==1)throw Error("Refused "+c);drawUI();return read(5)},list);
    const load=name=>p.evaluate(t=>{if(!accept(unpack(t)))throw Error("Failed to load sample");select("coat");return read(4)},bank(name));
    const sample=async name=>{
      const before=await p.evaluate(()=>api.digest());
      await p.click("#files");await button(name);await button("Continue");
      await p.waitForFunction(d=>api.digest()!==d,before);
      await tab("coat");
    };
    const past=t=>p.evaluate(t=>{tab="past";mapPast=pastBell=false;seek(t);return read(4)},t);
    const state=()=>p.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()]]);
    // What the page shows, and whether it sits under a Coat-style section heading.
    const shown=()=>p.evaluate(()=>{
      const page=$("glassNotes");
      if(!page)return null;
      const head=page.previousElementSibling;
      if(!head||!head.classList.contains("section")||head.firstChild.textContent!=="Notes on the glass")throw Error("Missing heading");
      if(page.parentElement!==side||[...page.children].some(x=>x.tagName!=="P"))throw Error("Not plain text");
      return [...page.children].map(x=>x.textContent);
    });
    // An independent reading of the evidence: whole-journal scans, no early exit.
    await p.evaluate(()=>{
      window.expectedNotes=()=>{
        if(f(2048)||read(154)>0)return [];
        const turns=[];
        for(let t=1;t<=read(4);t++)turns.push({t,c:read(20,t),home:read(21,t)===0,added:read(24,t)});
        const first=test=>(turns.find(test)||{t:0}).t,glint="the glint above the lamp";
        const knock=first(x=>[520,521,522,573,574,575].includes(x.c)),look=first(x=>x.c===533||x.c===516&&x.home);
        const out=[["first",knock&&look?(knock<look?"You knocked before I ever saw "+glint+".":"I saw "+glint+" before you ever knocked."):
          knock?"You knocked. I haven’t seen "+glint+" yet.":look?"I saw "+glint+". You haven’t knocked yet.":"Nobody has knocked yet."]];
        const rest=first(x=>x.c===535),choice=turns.find(x=>x.c===532||x.c===533);
        const seen=read(2)&8192?turns.find(x=>x.home&&(x.added&8192)):null;
        if(read(2)&16384)out.push(["night","At 02:14 I turned my back. You drew the cloth."]);
        else if(seen&&seen.t>1&&seen.c!==533){
          const minute=read(22,seen.t-1)%1440,asked=rest&&rest<seen.t&&minute>=134&&minute<240;
          out.push(["night",asked?"At 02:14 I turned my back. You looked.":"I caught you at the glass above the lamp."]);
        }
        if(read(15)===1)out.push(["bell","I rang the bell. You answered."]);
        else if(read(13)===5)out.push(["bell","I rang the bell. No answer yet."]);
        if(read(2)&4096)out.push(["shutter","I asked to close the glass myself. "+(choice.c===532?"You let me.":"You asked for one last look.")]);
        const kept=read(161),knocked=read(162);
        if(kept>0&&knocked===0)out.push(["slats","You leave the slats alone."]);
        if(kept>0&&knocked>0)out.push(["slats","You don’t always leave the slats alone."]);
        if(kept===0&&knocked>0)out.push(["slats","You knock on the slats."]);
        if(read(158)>1)out.push(["greeting",read(157)===4?"I know your hand on the glass now.":"I know your knock now."]);
        let hour=-1;
        for(let i=0;i<read(181);i++)if(api.episode(i,57)===1)hour=i;
        if(hour>=0){
          const back=api.episode(hour,55),gone=api.episode(hour,56),odds=api.episode(hour,24);
          // Her book shows the same forecast as "Your return".
          if(odds>50&&!(back>gone)||odds<50&&!(back<gone))throw Error("Forecast "+[back,gone,odds]);
          if(back+gone>0)out.push(["return","When you go, "+(back>gone?"I expect you back within the hour.":
            back<gone?"I don’t expect you back within the hour.":"I can’t tell if you’ll be back within the hour.")]);
        }
        if(read(360)===1&&read(368)+read(369)+read(370)>0)out.push(["theory",["Perhaps you’re my own knock coming back.",
          "Perhaps you’re only a clock.","Perhaps you’re only passing through.","Perhaps you remember what I forget."][read(371)]]);
        let lines=out;
        if(lines.length>6)lines=lines.filter(x=>x[0]!=="greeting");
        if(lines.length>6)lines=lines.filter(x=>x[0]!=="bell");
        return lines.map(x=>x[1]);
      };
    });
    const every=new Set();
    const note=lines=>{
      for(const s of lines){
        every.add(s);
        assert(!/\d/.test(s.replace("02:14",""))&&!/!|undefined|NaN|  /.test(s),"Wording "+s);
      }
    };
    // The Coat or History page against the reading of the same turn.
    const check=async(label,want)=>{
      const [lines,expected,hidden]=await p.evaluate(()=>[glassNotes(),expectedNotes(),f(2048)||read(154)>0]);
      const page=await shown();
      assert.deepEqual(lines,expected,label+" readouts");
      if(hidden)assert.equal(page,null,label+" private");
      else assert.deepEqual(page,expected,label+" page");
      assert(lines.length<=6,label+" length");
      if(want)assert.deepEqual(lines,want,label);
      note(lines);
      return lines;
    };
    const same=t=>p.evaluate(t=>{api.recall(t);return JSON.stringify(glassNotes())===JSON.stringify(expectedNotes())},t);

    // 1. A fresh game. First evening, then History never runs ahead.
    await tab("coat");
    await check("Fresh game",[L.none]);
    await tab("scene");await cmd(520);await tab("coat");await check("First knock",[L.knock]);
    await p.evaluate(()=>go(516));await tab("coat");await check("First look",[L.knockFirst]);
    const fresh=await state();
    assert.equal(await past(0),0);await check("History turn 0",[L.none]);
    assert.equal(await past(1),1);await check("History turn 1",[L.knock]);
    await tab("coat");assert.deepEqual(await state(),fresh);await check("Back to Coat",[L.knockFirst]);
    for(const [path,want] of [[[516],[L.look]],[[535],[L.none]],[[535,516],[L.look,L.night]],[[535,531],[L.none,L.cloth]],[[535,531,521],[L.knock,L.cloth]]]){
      await p.evaluate(()=>{api.new_game();resume()});
      await run(...path);await tab("coat");await check("Night "+path,want);
    }

    // 2. Saves → Hours · The Second Cup, then two visits through the room.
    await sample("Hours · The Second Cup");
    const cupStart=await state();
    await check("Second Cup",[L.lookFirst,L.cloth,L.ringing,L.gave]);
    await tab("scene");
    for(const c of [740,741,742,743,744])await cmd(c);
    // 4. The slats are drawn. Nothing shows, live or in History.
    assert.equal(await p.evaluate(()=>read(154)),1);
    await tab("coat");assert.equal(await shown(),null);assert.deepEqual(await p.evaluate(()=>glassNotes()),[]);
    const drawn=await p.evaluate(()=>read(4));
    await past(drawn);assert.equal(await shown(),null);
    await tab("scene");
    for(const c of [746,748])await cmd(c);
    const firstVisit=await p.evaluate(()=>read(4));
    await tab("coat");await check("Slats left alone",[L.lookFirst,L.cloth,L.ringing,L.gave,L.alone]);
    await tab("scene");
    for(const c of [751,740,741,742,743,744,745,746,748])await cmd(c);
    await tab("coat");await check("Second visit",[L.lookFirst,L.cloth,L.ringing,L.gave,L.sometimes,L.knockNow]);
    const cup=await state();
    // 3. History at the first visit knows nothing of the second.
    await past(firstVisit);await check("History, first visit",[L.lookFirst,L.cloth,L.ringing,L.gave,L.alone]);
    for(let t=cupStart[1]-3;t<=cup[1];t++){await past(t);await check("History "+t)}
    await tab("coat");assert.deepEqual(await state(),cup);
    // The same sample again. Knock before she shuts it, then rest a palm on the glass.
    await sample("Hours · The Second Cup");
    await tab("scene");
    for(const c of [740,741,742,743,745,746])await cmd(c);
    await tab("coat");await check("Knocked",[L.lookFirst,L.cloth,L.ringing,L.gave,L.slats]);
    await tab("scene");
    for(const c of [750,751,740,741,742,743,744,745,746,750])await cmd(c);
    await tab("coat");await check("Palm",[L.lookFirst,L.cloth,L.ringing,L.gave,L.slats,L.hand]);

    // A Life of Her Own. Her expectation follows the absences she has counted.
    const life=await p.evaluate(()=>{
      if(!accept(unpack(ferryTapes[1]))||![712,752].every(c=>api.play(c)===1))throw Error("Life");
      resume();select("coat");return read(5);
    });
    await check("Her own life",[L.lookFirst,L.cloth,L.ringing,L.gave]);
    const away=[];
    for(const [minutes,want] of [[30,null],[90,L.soon],[120,L.unsure],[120,L.late]]){
      away.push(await run(1024+minutes));
      await p.evaluate(()=>select("coat"));
      const lines=await check("Away "+minutes);
      assert.equal(lines.length,want?5:4);if(want)assert.equal(lines[4],want);
      await run(534);await p.evaluate(()=>select("coat"));await check("Back from "+minutes);
    }
    for(let t=life;t<=away[3]+1;t++){await past(t);await check("History "+t)}
    await past(away[1]);assert.equal((await check("History, second absence"))[4],L.soon);
    await past(away[2]);assert.equal((await check("History, third absence"))[4],L.unsure);
    await tab("coat");

    // The Long Way: every early turn, then the bell and the shutter in History.
    const end=await load("The-Long-Way");
    await check("The Long Way",[L.lookFirst,L.cloth,L.answered,L.gave]);
    const marks=await p.evaluate(()=>{
      const end=read(5),when=test=>{
        let lo=0,hi=end;
        while(lo<hi){const mid=(lo+hi)>>1;api.recall(mid);if(test())hi=mid;else lo=mid+1}
        return lo;
      };
      const bell=when(()=>read(15)===1),closed=when(()=>(read(2)&(2048|4096))!==0),home=when(()=>(read(2)&4096)!==0);
      api.recall(end);return {bell,closed,home};
    });
    assert(marks.closed<marks.home&&marks.bell>12,JSON.stringify(marks));
    const long=await state();
    for(let t=0;t<=160;t++)assert(await same(t),"The Long Way turn "+t);
    for(let t=0;t<=end;t+=211)assert(await same(t),"The Long Way turn "+t);
    for(const t of [3,4,5,6,11,12,marks.bell-1,marks.bell,marks.closed-1,marks.closed,marks.home-1,marks.home,end]){
      assert.equal(await past(t),t);await check("History "+t);
    }
    await past(3);await check("Before the first look",[L.none]);
    await past(4);await check("The first look",[L.look]);
    await past(12);await check("The first knock",[L.lookFirst,L.cloth]);
    await past(marks.bell);assert((await check("Bell answered")).includes(L.answered));
    await past(marks.bell-1);assert(!(await check("Before the answer")).includes(L.answered));
    await past(marks.closed-1);assert(!(await check("Before the shutter")).includes(L.gave));
    // 4. The shutter is closed. The page stays shut in History.
    await past(marks.closed);assert.equal(await shown(),null);
    assert.equal(await p.evaluate(()=>{for(let t=1;t<=read(5);t++){api.recall(t);if(f(2048)&&glassNotes().length)return t}return 0}),0);
    await past(marks.home);assert((await check("Home")).includes(L.gave));
    await tab("coat");assert.deepEqual(await state(),long);

    // One last look. The shutter closes live with the page shut, then her note.
    const watched=await p.evaluate(t=>{
      if(!accept(unpack(t)))throw Error("One Key");
      const list=[];for(let i=1;i<=read(5);i++)list.push(read(20,i));
      api.new_game();
      for(const c of list){if(api.play(c===532?533:c)!==1)throw Error("Replay "+c);if(c===532)break}
      select("coat");return read(2)&2048;
    },bank("One-Key"));
    assert(watched);assert.equal(await shown(),null);assert.deepEqual(await p.evaluate(()=>glassNotes()),[]);
    assert.match(await p.locator("#title").innerText(),/Behind the glass/i);
    await p.evaluate(()=>{for(let i=0;i<4&&(read(2)&2048);i++)if(api.play(534)!==1)throw Error("Wait");select("coat")});
    await check("One last look",[L.lookFirst,L.cloth,L.watched]);

    // The Inner Life, A Life of Her Own and every sample in the bank.
    for(const [name,want] of [["Three-Photographs",L.echo],["From-This-Side",L.clock],["The-White-Lie",L.witness],
      ["Hourly-Returns",L.soon],["One-Long-Absence",L.late],["Sixteen-Trees",L.alone],["Night-Bell",L.answered],
      ["Two-Keys",L.ringing],["A-Pipe-Could-Do-That",L.gave],["The-Inner-Life",L.gave]]){
      await load(name);
      assert((await check(name)).includes(want),name);
    }
    for(const name of fs.readdirSync("extras/panel-bank").filter(n=>n.endsWith(".whs")).map(n=>n.slice(0,-4))){
      await load(name);await check(name);
    }
    await sample("A month apart");
    assert(await p.evaluate(()=>read(181))>0,"Her own month");
    assert(!(await check("A month apart")).some(s=>/hour/.test(s)),"No returns counted yet");

    // Readouts no sample reaches: an old save caught at the glass, the passing
    // visitor, and full pages where the greeting and then the bell give way.
    const fake=(value,cmds,minutes,ep)=>p.evaluate(([value,cmds,minutes,ep])=>{
      const real=api;
      const readout=(k,i)=>k===20?cmds[i]??0:k===21?0:k===22?minutes[i]??0:k===24?(i===value.sawAt?8192:0):k in value?value[k]:0;
      const episode=(i,k)=>ep[i]?.[k]??-1;
      try{api={...real,readout,episode};return [glassNotes(),expectedNotes()]}finally{api=real}
    },[value,cmds,minutes,ep]);
    const cases=[
      [[{2:8192,4:2,5:2,sawAt:2},[0,516,520],[0,600,601],[]],[L.lookFirst,L.caught]],
      [[{2:8192|131072,4:3,5:3,sawAt:3},[0,535,534,516],[0,134,900,901],[]],[L.look,L.caught]],
      [[{2:4096,4:3,5:3,360:1,368:0,369:1,370:0,371:2},[0,520,516,532],[],[]],[L.knockFirst,L.gave,L.passing]],
      [[{2:4096|16384,4:3,5:3,13:5,15:1,161:2,162:0,157:2,158:3,181:1,360:1,368:2,371:3},[0,520,516,532],[],[{24:83,55:4,56:0,57:1}]],
        [L.knockFirst,L.cloth,L.gave,L.alone,L.soon,L.witness]],
      [[{2:4096|16384,4:3,5:3,13:5,161:0,162:3,157:4,158:2,181:2},[0,520,516,532],[],[{24:14,55:0,56:5,57:1},{24:20,55:0,56:3,57:2}]],
        [L.knockFirst,L.cloth,L.ringing,L.gave,L.slats,L.late]]
    ];
    for(const [args,want] of cases){
      const [lines,expected]=await fake(...args);
      assert.deepEqual(lines,expected);assert.deepEqual(lines,want);note(lines);
    }
    assert.equal(await p.evaluate(()=>typeof api.readout==="function"&&read(5)>0),true);

    assert.deepEqual(Object.values(L).filter(s=>!every.has(s)),[],"Every line was shown");
    assert.deepEqual(errors,[]);
    console.log("Notes on the glass passed. All "+every.size+" lines, first evening, both nights, the bell, the shutter both ways, two Second Cup runs, her returns, theories, History and privacy.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
