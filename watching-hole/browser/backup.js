// WHB1 wraps the unchanged game tape plus its browser-only annotations.
// A preview runs on a second engine. The current one stays playable on error.
const backupButtons=(()=>{
  const MAX=100000,MAGIC=0x31424857;
  let previous=null;
  const count=n=>n+" margin"+(n===1?"":"s");
  function crc(bytes){
    let v=-1;
    for(const b of bytes){
      v^=b;
      for(let bit=0;bit<8;bit++)v=(v>>>1)^((v&1)?0xedb88320:0);
    }
    return (~v)>>>0;
  }
  function check(meta,turns){
    const {saved,realTime,carry,deepPost,notes}=meta;
    if(!Number.isSafeInteger(saved)||saved<0||saved>8640000000000000||
      typeof realTime!=="boolean"||typeof deepPost!=="boolean"||
      !Number.isInteger(carry)||carry<0||carry>=60000||
      !Array.isArray(notes)||notes.length>48)throw Error();
    const seen=new Set();
    for(const row of notes){
      if(!Array.isArray(row)||row.length!==2||!Number.isInteger(row[0])||
        row[0]<0||row[0]>turns||seen.has(row[0])||!shortLine(row[1]))throw Error();
      seen.add(row[0]);
    }
    return JSON.stringify({saved,realTime,carry,deepPost,notes});
  }
  function snapshot(saved=Date.now()){
    const tape=saveBytes(),meta={saved,realTime,carry,deepPost,notes:Array.from(myLines)};
    const tail=new TextEncoder().encode(check(meta,read(5)));
    const raw=new Uint8Array(tape.length+tail.length+12),view=new DataView(raw.buffer);
    if(tape.length<16||tape.length>40016||raw.length>MAX)throw Error();
    view.setUint32(0,MAGIC,true);view.setUint32(4,tape.length,true);
    raw.set(tape,8);raw.set(tail,8+tape.length);
    view.setUint32(raw.length-4,crc(raw.subarray(0,-4)),true);
    return raw;
  }
  function download(){
    try{
      const saved=Date.now(),raw=snapshot(saved),link=make("a");
      const date=new Date(saved).toISOString().slice(0,19).replace(/:/g,"-")+"Z";
      link.download="Watching-Hole-"+date+"-turn-"+read(5)+".whb";
      link.href=URL.createObjectURL(new Blob([raw],{type:"application/octet-stream"}));
      link.click();setTimeout(()=>URL.revokeObjectURL(link.href),30000);
    }catch(e){reject("Could not make a complete backup. Try Export save to keep the game tape.")}
  }
  function reject(msg){
    modal("Run unchanged");
    body.append(make("p","caution",msg),button("Back to Saves",()=>$("files").click(),"control wide"));
    popup.scrollTop=0;
  }
  async function inspect(raw){
    if(raw.length<29||raw.length>MAX)throw Error();
    const view=new DataView(raw.buffer,raw.byteOffset,raw.length),n=view.getUint32(4,true);
    if(view.getUint32(0,true)!==MAGIC||n<16||n>40016||8+n>=raw.length-4||
      view.getUint32(raw.length-4,true)!==crc(raw.subarray(0,-4)))throw Error();
    const tape=raw.subarray(8,8+n);
    const json=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(raw.subarray(8+n,-4));
    const meta=JSON.parse(json);
    // Re-serialization also rejects duplicate keys, unrecognized fields and trailing data.
    if(check(meta,view.getUint16(12,true))!==json)throw Error();
    const twin=(await WebAssembly.instantiate(unpack(binary),{})).instance.exports;
    const ram=new Uint8Array(twin.memory.buffer),base=api.plates_buf();
    const ink=plates.length*3/4-(plates.endsWith("==")?2:plates.endsWith("=")?1:0);
    ram.set(U.subarray(base,base+ink),twin.plates_buf());
    if(!twin.new_game())throw Error();
    ram.set(tape,twin.savebuf());
    if(twin.decode(n)!==1||twin.readout(5,0)!==view.getUint16(12,true))throw Error();
    return {tape:btoa(String.fromCharCode(...tape)),meta,twin,ram};
  }
  function install({tape,meta,twin,ram},local){
    if(conflict||parked!==null||local!==keep)return reject("The save changed. Reopen Saves and try again.");
    let next,before;
    try{
      const now=Date.now();
      before=snapshot(now);
      const {carry,realTime,deepPost,notes}=meta;
      next=JSON.stringify({tape,at:now,carry,realTime,deepPost,notes});
      // A single atomic storage write precedes the in-memory switch.
      if(local){
        if(localStorage.getItem(storageKey)!==model){
          stale();return reject("Another tab saved first. Back up this run before reloading.");
        }
        localStorage.setItem(storageKey,next);
      }
    }catch(err){return reject("Could not save this backup here. Check available storage and try again.")}
    if(local)model=next;
    previous=before;
    api=twin;U=ram;housePlanner=null;
    realTime=meta.realTime;carry=meta.carry;deepPost=meta.deepPost;
    myLines.clear();for(const [turn,line] of meta.notes)myLines.set(turn,line);
    nightLens=true;nightCamera=0;hourBearing=-1;stopWatch();seaTarget=0;
    point=false;waypoint=-1;clockInfo="";problem("");
    $("saveState").textContent=local?"Restored locally  /  "+read(5)+" turns":"Session only · Export to keep";
    popup.close();select("scene");
  }
  async function preview(file,undo=false){
    if(!file)return;
    const loading=make("p","","Checking the tape and its margins…");
    modal("Checking backup");loading.setAttribute("role","status");body.append(loading);popup.scrollTop=0;
    const active=()=>popup.open&&loading.isConnected;
    let result;
    try{
      if(!undo&&file.size>MAX)throw Error();
      result=await inspect(undo?file:new Uint8Array(await file.arrayBuffer()));
    }catch(err){
      if(active())reject("Choose a valid .whb backup. For a .whs tape, use Load save file.");
      return;
    }
    if(!active())return;
    if(conflict)return reject("Another tab changed this save. Back up this run before reloading.");
    const {meta,twin}=result,r=k=>twin.readout(k,0),local=keep;
    modal(undo?"Previous run":"Restore backup?");
    const sheet=make("section","archive-slip");
    sheet.id="archivePreview";sheet.setAttribute("aria-live","polite");
    const where=(r(2)&2048)||r(154)>0?"Shutter closed":rooms[r(0)].name;
    sheet.append(make("div","micro","Verified  /  Turn "+r(5)),make("strong","",where),
      make("div","",stamp(r(3))+" · "+count(meta.notes.length)),
      make("div","muted","Away clock "+(meta.realTime?"on":"off")+" · "+(meta.carry/1000)+" s carried"),
      make("div","muted","Night Post · "+(meta.deepPost?"Deep routes":"Street rounds")),
      make("div","muted","Copied "+new Date(meta.saved).toLocaleString()));
    const confirm=button(undo?"Recover this run":"Restore this backup",()=>{
      if(popup.open&&confirm.isConnected&&result)install(result,local);
    },"primary wide");
    confirm.id="archiveConfirm";
    // A dismissed preview must release its WebAssembly memory even if Saves stays closed.
    popup.addEventListener("close",()=>{result=null;confirm.onclick=null},{once:true});
    body.append(sheet,make("p","","This replaces turn "+read(5)+" and "+count(myLines.size)+". Recover the previous run in Saves until you reload or restore again."),
      make("p","muted",meta.realTime?"The away clock starts again here. Time in the file won't count.":"The away clock will stay off."));
    if(!local)body.append(make("p","caution","Session only. Your browser save will stay untouched. Back up again before closing."));
    body.append(button("Back up current run",download,"control wide"),confirm,
      button("Cancel",()=>popup.close(),"quiet wide"));
    popup.scrollTop=0;
  }
  function buttons(){
    const kit=make("section","archive-kit"),input=make("input");
    input.type="file";input.id="archiveFile";input.accept=".whb,application/octet-stream";input.hidden=true;
    input.onchange=()=>{const file=input.files[0];input.value="";preview(file)};
    const out=button("Back up everything",download,"primary wide");
    const load=button("Restore backup",()=>input.click(),"control wide");
    out.id="archiveOut";load.id="archiveIn";
    kit.append(make("div","micro","Full backup  /  .whb"),
      make("p","muted","The present, your margins, the away clock and route setting in one file. Anyone with the file can read your lines."),
      out,load,input);
    if(previous){
      const undo=button("Recover previous run",()=>preview(previous,true),"quiet wide");
      undo.id="archiveUndo";kit.append(undo);
    }
    return [kit];
  }
  // Load save file hands a .whb here instead of rejecting it.
  buttons.preview=file=>preview(file);
  return buttons;
})();
