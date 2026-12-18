/* Bind the verified panel indexes, source command tapes, art and renderer
 * into one offline extractor. No dependency on the original frames.bin. */
const fs=require("node:fs"),path=require("node:path"),vm=require("node:vm");
const get=name=>fs.readFileSync(name), b64=name=>get(name).toString("base64");
const {rooms,districts}=JSON.parse(get("build/atlas.json"));
// Keep the game's street names in sync without embedding its full dialogue.
const voice=String(get("browser/place_voice.js"));
const places=vm.runInNewContext(voice+"\nrooms.map(r=>placeName(r.id))",{rooms});
const labels=rooms.map(r=>r.name);
function pack(root){
  const source=JSON.parse(get(path.join(root,"frames.json")));
  const names=new Set(source.records.map(r=>r.save||"tour.whs"));
  const tapes=Object.fromEntries([...names].map(n=>[n,b64(path.join(root,n))]));
  return {source,tapes,labels};
}
// Each journal is optional. Bake only the relevant lines, using the same
// script as the game. The pictures themselves are always rendered live.
function journals(){
  const out={};
  for(const [key,file] of [["rounds","The-Night-Rounds.whs"],["nights","Four-Nights.whs"]]){
    const src=path.join("build",file);
    if(!fs.existsSync(src))continue;
    const body=get(src),api=new WebAssembly.Instance(new WebAssembly.Module(get("build/watch.wasm"))).exports;
    const read=(k,r=0)=>api.readout(k,r);
    new Uint8Array(api.memory.buffer).set(body,api.savebuf());
    if(!api.decode(body.length)||read(280)!==1)throw Error("Invalid rounds journal "+file);
    const item=out[key]={file,tape:body.toString("base64")};
    if(key==="nights"){
      const n=read(281);
      if(!n)throw Error("Missing stops in "+file);
      const story=voice+"\n"+get("browser/round_voice.js")+"\n({roundJobs,roundLine})";
      const {roundJobs,roundLine}=vm.runInNewContext(story,{rooms,districts,read,api});
      item.jobs=roundJobs;
      item.diary=Array.from({length:n},(_,i)=>roundLine(i));
    }
  }
  return out;
}
// A complete four-year journal supplies sixteen dated cards. Use the same
// letter writer as the player, including the mark history of each watch.
function yearAlbum(){
  const file="build/Four-Years.whs";
  if(!fs.existsSync(file))return null;
  const body=get(file),api=new WebAssembly.Instance(new WebAssembly.Module(get("build/watch.wasm"))).exports;
  const read=(k,r=0)=>api.readout(k,r);
  new Uint8Array(api.memory.buffer).set(body,api.savebuf());
  if(!api.decode(body.length)||read(430)!==1||read(433)!==16)throw Error("Incomplete Long Years journal");
  const script=voice+"\n"+get("browser/year_cards.js")+"\n({yrCardTitle,yrLetter,ycSeasons})";
  const {yrCardTitle,yrLetter,ycSeasons}=vm.runInNewContext(script,{rooms,districts,read,api});
  const cards=Array.from({length:16},(_,q)=>{
    const i=read(435,q),lines=yrLetter(q,i);
    if(!lines.length||api.year_step(i,15)!==q)throw Error("Missing Long Years card "+q);
    return {title:yrCardTitle(q),season:ycSeasons[q%4],lines};
  });
  return {tape:body.toString("base64"),cards};
}
const data={
  years:yearAlbum(),
  atlas:{codes:rooms.map(r=>r.code),places,districts,tape:b64("build/The-Watershed.whs")},
  journals:journals(),
  inner:fs.existsSync("build/The-Other-Chair.whs")?b64("build/The-Other-Chair.whs"):null,
  house:fs.existsSync("build/The-Parcel-Lift.whs")?b64("build/The-Parcel-Lift.whs"):null,
  masters:String(get("assets/plates.txt")).trim().split(/\r?\n/),
  binary:b64("build/watch.wasm"),plates:b64("assets/ink.pak"),
  editions:{"512":pack("build/panel-bank"),"256":pack("build/panel-256")}
};
const text=String(get("browser/press.html")).replace("@@DATA@@",()=>JSON.stringify(data).replace(/</g,"\\u003c"))
  .replace(/@@(display|mono|body)@@/g,(_,face)=>b64("assets/fonts/"+face+".ttf"));
fs.writeFileSync(process.argv[2]||"build/Panel-Press.html",text);
console.log("Panel Press",Buffer.byteLength(text),"bytes");
