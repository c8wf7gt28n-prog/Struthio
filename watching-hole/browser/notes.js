/* Notes on the glass. Kas keeps her own record of you, in her hand. Every
 * line is read at the selected turn: readouts at the cursor and the journal
 * up to it, as in the coat lining. History shows only what she had written
 * by then. While the shutter or the slats are closed the page stays shut. */
function glassNotes(){
  if(!api||f(2048)||read(154))return [];
  const end=read(4),saw=f(8192),home=f(4096),notes=[];
  // One pass, stopping once every turn she refers to has been found.
  // A look is the glass above the lamp (her room, fifth view) or the last look.
  let knock=0,look=0,rest=0,sawAt=0,shut=0;
  for(let t=1;t<=end&&!(knock&&look&&(sawAt||!saw)&&(shut||!home));t++){
    const c=read(20,t),here=read(21,t)===0;
    if(!knock&&(c>=520&&c<=522||c>=573&&c<=575))knock=t;
    if(!look&&(c===516&&here||c===533))look=t;
    if(!rest&&c===535)rest=t;
    if(saw&&!sawAt&&here&&(read(24,t)&8192))sawAt=t;
    if(home&&!shut&&(c===532||c===533))shut=t;
  }
  notes.push(["first",!knock&&!look?"Nobody has knocked yet.":
    !look?"You knocked. I haven’t seen the glint above the lamp yet.":
    !knock?"I saw the glint above the lamp. You haven’t knocked yet.":
    knock<look?"You knocked before I ever saw the glint above the lamp.":"I saw the glint above the lamp before you ever knocked."]);
  if(f(16384))notes.push(["night","At 02:14 I turned my back. You drew the cloth."]);
  else if(sawAt>1&&read(20,sawAt)!==533){
    // Old saves could be caught at the glass outside her question at 02:14.
    const m=read(22,sawAt-1)%1440;
    notes.push(["night",rest&&rest<sawAt&&m>=134&&m<240?"At 02:14 I turned my back. You looked.":"I caught you at the glass above the lamp."]);
  }
  if(read(15))notes.push(["bell","I rang the bell. You answered."]);
  else if(read(13)===5)notes.push(["bell","I rang the bell. No answer yet."]);
  if(shut)notes.push(["shutter",read(20,shut)===532?"I asked to close the glass myself. You let me.":
    "I asked to close the glass myself. You asked for one last look."]);
  const kept=read(161),knocked=read(162);
  if(kept||knocked)notes.push(["slats",!knocked?"You leave the slats alone.":
    kept?"You don’t always leave the slats alone.":"You knock on the slats."]);
  if(read(158)>=2)notes.push(["greeting",read(157)===4?"I know your hand on the glass now.":"I know your knock now."]);
  // Her expectation for the first hour, from the absences she had counted
  // when she last worked it out. "Your return" in her book shows the same.
  for(let i=read(181)-1;i>=0;i--){
    if(api.episode(i,57)!==1)continue;
    const back=api.episode(i,55),gone=api.episode(i,56);
    if(back+gone>0)notes.push(["return",back>gone?"When you go, I expect you back within the hour.":
      gone>back?"When you go, I don’t expect you back within the hour.":"When you go, I can’t tell if you’ll be back within the hour."]);
    break;
  }
  if(read(360)===1&&read(368)+read(369)+read(370)>0)notes.push(["theory",["Perhaps you’re my own knock coming back.",
    "Perhaps you’re only a clock.","Perhaps you’re only passing through.","Perhaps you remember what I forget."][read(371)]]);
  // A page holds about six lines. The greeting and then the bell give way.
  let page=notes;
  for(const kind of ["greeting","bell"])if(page.length>6)page=page.filter(n=>n[0]!==kind);
  return page.map(n=>n[1]);
}
function glassNotesSection(){
  const lines=glassNotes();
  if(!lines.length)return;
  section("Notes on the glass","In her hand");
  const page=make("div","glassNotes");page.id="glassNotes";
  for(const s of lines)page.append(make("p","",s));
  side.append(page);
}
