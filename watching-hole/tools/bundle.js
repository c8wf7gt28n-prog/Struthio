const fs=require('node:fs');
const load=file=>fs.readFileSync(file);
const b64=file=>load(file).toString('base64');
const moduleBytes=load('build/watch.wasm');
const wasm=new WebAssembly.Module(moduleBytes);
if(WebAssembly.Module.imports(wasm).length) throw Error("This edition must run offline");
const styling=name=>String(load("browser/"+name+".css")).replace(/@@(\w+)@@/g,(_,k)=>b64("assets/fonts/"+k+".ttf"));
const sample=new WebAssembly.Instance(wasm).exports;
const ram=new Uint8Array(sample.memory.buffer);
const home=load("extras/panel-bank/After-the-shutter.whs");
ram.set(home,sample.savebuf());
if(!sample.new_game()||sample.decode(home.length)!==1||sample.play(570)!==1)throw Error("Chair sample failed");
const chair=Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+sample.encode()));
fs.writeFileSync("build/Six-Minutes.whs",chair);
for(const n of [571,1030,572,...Array.from(String(sample.readout(53,0)),x=>572+Number(x)),576,577,578,579,1030,581,582,583])
  if(sample.play(n)!==1) throw Error("Address start failed at "+n);
const address=Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+sample.encode()));
fs.writeFileSync("build/Second-Address.whs",address);
ram.set(home,sample.savebuf());
if(!sample.new_game()||sample.decode(home.length)!==1||sample.play(16)!==1||sample.play(46080)!==1)throw Error("Night start failed");
const len=sample.encode();
const post=Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+len));
fs.writeFileSync("build/Night-Shift.whs",post);
const css=styling("screen")+styling("table")+styling("album")+styling("compact")+styling("layers")+styling("strata")+styling("hours")+styling("weather")+styling("life")+styling("mind")+styling("footsteps")+styling("chimes")+styling("thread")+styling("fork")+styling("mouse")+styling("sky")+styling("cuts")+styling("city")+styling("land")+styling("paths")+styling("district")+styling("rounds")+styling("duty")+styling("house")+styling("gates")+styling("keeps")+styling("notes")+styling("memory_map")+styling("inner")+styling("backup")+styling("year_cards")+styling("years");
const words=JSON.parse(load("build/words.json"));
const masters=[],images=require("./word_art")(wasm,words,masters);
// The standalone reader carries every PNG. The game already contains
// the original one-bit plates, so its iframe can borrow them by number.
function dictionary(pictures){
const desk=String(load("browser/wordbook.html")).replace("@@CSS@@",()=>styling("wordbook"))
   .replace("@@DATA@@",()=>"const book="+JSON.stringify(words).replace(/</g,"\\u003c")+",pictures="+JSON.stringify(pictures)+";")
   .replace("@@READER@@",()=>String(load("browser/association.js"))+"\n"+String(load("browser/wordbook.js")));
if(desk.includes("@@"))throw Error("Unexpanded word book field");
return desk;
}
const desk=dictionary(images),gameDesk=dictionary(images.map((s,i)=>masters[i]??s));
fs.writeFileSync("Kasandras-Word-Book.html",desk);
console.log("Word book built.",Buffer.byteLength(desk),"bytes.");
const ferryTapes=["One-Key","Two-Keys"].map(name=>b64("extras/panel-bank/"+name+".whs"));
for(const encoded of ferryTapes){
  const key=Buffer.from(encoded,"base64");
  ram.set(key,sample.savebuf());
  if(sample.decode(key.length)!==1||sample.play(608)!==1)throw Error("Invalid Night Ferry start");
}
const deepBytes=Buffer.from(ferryTapes[1],"base64");
ram.set(deepBytes,sample.savebuf());
if(sample.decode(deepBytes.length)!==1||![2,4,696].every(c=>sample.play(c)===1))throw Error("Deep End start failed");
fs.writeFileSync("build/The-Deep-End.whs",Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+sample.encode())));
for(const [name,steps] of [["The-Second-Cup",[712]],["Salt-Orchard",[712,2,4,140,729]]]){
  ram.set(deepBytes,sample.savebuf());
  if(sample.decode(deepBytes.length)!==1||!steps.every(c=>sample.play(c)===1))throw Error("Bad Hours start "+name);
  fs.writeFileSync("build/"+name+".whs",Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+sample.encode())));
}
require("./orchard")(sample);
for(const [name,delta] of [["Her-First-Day",1440],["A-Month-Apart",44640]]){
  ram.set(deepBytes,sample.savebuf());
  if(!sample.decode(deepBytes.length)||![712,752,1024+delta].every(c=>sample.play(c)===1))throw Error(name);
  const n=sample.encode(),digest=sample.digest();
  if(sample.readout(181,0)!==delta/60||!sample.decode(n)||sample.digest()!==digest)throw Error("Replay "+name);
  fs.writeFileSync("build/"+name+".whs",Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+n)));
}
// Run the two visits with no intervening movement or priority change at a decision.
// The shelter request is cleared immediately to mark a return without spending time.
for(const [name,count,goal,forecast] of [["Hourly-Returns",9,0,90],["One-Long-Absence",1,265,33]]){
  ram.set(deepBytes,sample.savebuf());
  const steps=[712,752,...Array.from({length:count},()=>[1024+540/count,755,754]).flat(),1084];
  if(!sample.decode(deepBytes.length)||!steps.every(c=>sample.play(c)===1))throw Error(name);
  if(sample.episode(9,2)!==265||sample.episode(9,5)!==goal||sample.episode(9,24)!==forecast)throw Error("Return experiment "+name);
  const n=sample.encode();
  fs.writeFileSync("build/"+name+".whs",Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+n)));
}
for(const [name,steps] of [["The-Tin-Mouse",[5344]],["A-Sky-Indoors",[45664]],["The-Short-Way",[764,45664]],["Last-Star",[10384]],["First-Letter",[1384]],["The-Seventeenth-Light",[10444,794,800,791]],["A-Place-of-Their-Own",[10444,794,800,791,766,6784]]]){
  ram.set(deepBytes,sample.savebuf());
  if(!sample.decode(deepBytes.length)||![712,752,761,...steps].every(c=>sample.play(c)===1))throw Error(name);
  const n=sample.encode(),digest=sample.digest();
  if(!sample.decode(n)||sample.digest()!==digest)throw Error("Replay "+name);
  fs.writeFileSync("build/"+name+".whs",Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+n)));
}
for(const [name,steps] of [["The-Night-Rounds",[806]],["Four-Nights",[806,6784]],["The-Watershed",[]],["Water-in-the-Post",[48000+16,803,803]]]){
  ram.set(deepBytes,sample.savebuf());
  if(!sample.decode(deepBytes.length)||![712,752,761,802,...steps].every(c=>sample.play(c)===1))throw Error(name);
  fs.writeFileSync("build/"+name+".whs",Buffer.from(ram.slice(sample.savebuf(),sample.savebuf()+sample.encode())));
}
const tableTapes=["Supper","Pilot"].map(name=>b64("extras/panel-bank/"+name+".whs"));
tableTapes.push(require("./long_way")(wasm));
for(const encoded of tableTapes){
  const tape=Buffer.from(encoded,"base64");
  ram.set(tape,sample.savebuf());
  if(sample.decode(tape.length)!==1||sample.play(645)!==1)throw Error("Invalid Fourth Place start");
}
require("./house_samples")(sample,home,JSON.parse(load("build/atlas.json")));
const houseTapes=["The-House-Key","Before-the-Cut","The-Parcel-Lift"].map(n=>b64("build/"+n+".whs"));
require("./inner_samples")(sample);
const innerTapes=["The-Inner-Life","A-Pipe-Could-Do-That","Three-Photographs","The-White-Lie","The-Other-Chair","From-This-Side"].map(n=>b64("build/"+n+".whs"));
require("./year_samples")(sample);
const yearTapes=["The-Long-Years","First-Spring","Four-Years"].map(n=>b64("build/"+n+".whs"));
const data='const yearTapes='+JSON.stringify(yearTapes)+';const innerTapes='+JSON.stringify(innerTapes)+';const houseTapes='+JSON.stringify(houseTapes)+';const surfaceTape="'+home.toString('base64')+'";const tableTapes='+JSON.stringify(tableTapes)+';const ferryTapes='+JSON.stringify(ferryTapes)+';const addressTape="'+address.toString("base64")+'";const chairTape="'+chair.toString("base64")+'";const openingPost="'+post.toString('base64')+'";const bookHTML="'+Buffer.from(gameDesk).toString('base64')+'",wordGates='+String(load("build/word-gates.json"))+';'+'const atlas='+String(load("build/atlas.json")).replace(/</g,"\\u003c")+
  ',binary="'+moduleBytes.toString('base64')+'",plates="'+b64("assets/ink.pak")+'";';
const html=String(load("browser/shell.html")).replace('@@CSS@@',()=>css)
    .replace('@@DATA@@',()=>data).replace('@@GAME@@',()=>String(load("browser/game.js")).replace("/* ALBUM */",()=>String(load("browser/album.js"))).replace("/* TABLE */",()=>String(load("browser/table.js"))).replace("/* POST */",()=>["night","compact","layers","strata","visits","weather","hours","life_lines","life","mind","footsteps","chimes","thread","fork","tin","letters","mouse","sky","cuts","place_voice","city","paths","land","round_voice","district","rounds","duty","key_plan","house","gates","keeps","notes","memory_map","inner","backup","year_cards","watch_notes","years"].map(n=>String(load("browser/"+n+".js"))).join("\n")).replace("/* ADDRESS */",()=>String(load("browser/address.js"))).replace("/* FERRY */",()=>String(load("browser/ferry.js"))).replace("/* SIX */",()=>String(load("browser/six.js"))));
if(html.includes('@@')) throw Error("Unexpanded field");
fs.writeFileSync('The-Watching-Hole.html',html);
console.log('Offline game built.',Buffer.byteLength(html),'bytes.');
