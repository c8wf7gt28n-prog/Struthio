/* The album is an index into the C journal. Switching views, printing,
 * looking for a return and scrubbing the two routes never write turns. */
const yrStarts=["The Long Years","First spring","Four years"];
const yrActs=["On the road","A new room","Fitting a brace","Hanging a line","With the cat","Taking a rest","Tending the garden","Back at your photograph"];
function yrSample(i){
  confirmed("Open “"+yrStarts[i]+"”?",()=>{
    if(!accept(unpack(yearTapes[i])))return problem("Couldn’t read this volume.");
    resume();popup.addEventListener("close",()=>openYears(i===1?2:0),{once:true});
  });
}
function yrDoor(){
  const known=read(430)===1;
  if(!known&&(tab==="past"||!yes(890)))return;
  const b=button(known?"The Long Years · Day "+read(432):"Begin The Long Years",()=>{
    if(known)return openYears();
    modal("Begin The Long Years?");
    body.append(make("p","","Kas keeps her earlier rounds in the first book. From here on, she writes once every six hours for up to four years. You can still read every earlier stop."),
      make("p","","This change is permanent for this playthrough. Keep a backup if you want to continue the quarter-hour rounds separately."),
      ...backupButtons(),button("Open the new book",()=>{
        if(!yes(890))return;
        go(890);if(read(430)===1){popup.close();popup.addEventListener("close",()=>openYears(),{once:true})}
      },"primary wide"),button("Stay here",()=>popup.close(),"quiet wide"));
    popup.scrollTop=0;
  },"control wide");b.id="yrDoor";side.prepend(b);
}
function openYears(initial=0){
  if(popup.open||read(430)!==1)return;
  stopWatch();modal("The Long Years");popup.className="inner years";
  const live=tab!=="past"&&read(4)===read(5);
  let turn=read(4),page=initial,i=read(431)-1,view=read(432)>=1461?3:2,cam=0,card=-1,timer=0,mini=false,contrast=false;
  const nav=make("nav","yrNav"),host=make("div","yrHost");
  host.id="yrBody";body.append(nav,host);
  const fresh=()=>host.isConnected&&popup.open&&turn===read(4)&&read(430)===1;
  const el=(p,t,c="",s="")=>{const e=make(t,c,s);p.append(e);return e};
  const box=(p,c)=>el(p,"div","yr"+c);
  const say=(p,s)=>el(p,"p","yrText",s);
  const label=(p,s)=>el(p,"div","yrLabel",s);
  const key=(p,id,s,fn,cls="control")=>{
    const e=button(s,()=>{if(fresh())fn()},cls);e.id="yr"+id;p.append(e);return e;
  };
  const pos=r=>rooms[r].code+" · "+placeName(r);
  const at=(t,k)=>api.year_step(t,k),voice=watchNotes(at,placeName);
  const date=t=>ycSeasons[at(t,15)&3]+" "+(1+(at(t,15)>>2))+"  /  Day "+(1+(t>>2))+"  /  "+time(at(t,0));
  const stop=()=>{clearTimeout(timer);timer=0};
  function open(j){stop();page=j;show();popup.scrollTop=0}
  function play(c){
    if(!live||!yes(c)||!fresh())return;
    stop();const n=read(433);go(c);
    if(read(430)!==1){popup.close();return}
    turn=read(4);i=read(431)-1;
    if(c>=896)card=c-896;
    if(read(433)>n){card=-1;page=2;popup.scrollTop=0}
    if(read(432)===1461)view=3;
    show();
  }
  function picture(p,id,ptr,alt,small=false){
    const c=el(p,"canvas","yrFrame");c.id="yr"+id;
    c.setAttribute("role","img");c.setAttribute("aria-label",alt);
    c.width=small?416:800;c.height=small?240:480;
    const pen=c.getContext("2d",{alpha:false}),img=pen.createImageData(c.width,c.height);
    if(ptr){paint(ptr,img);pen.putImageData(img,0,0)}
    return c;
  }
  function save(p,c){
    key(p,"Save","Save PNG",()=>{const a=make("a");a.href=c.toDataURL();a.download="Kas-"+read(432)+"-"+view+".png";a.click()},"quiet");
  }
  function clocks(p){
    if(!live){say(p,"History is read-only. Return to Live to pass time or put a thumbprint on a card.");return}
    if(read(431)>=5844){
      say(p,"All sixteen seasons are in the box. The last watch is here whenever you want it.");
      key(p,"All","Read her last letter",()=>{card=15;open(2)},"primary wide");return;
    }
    if(!read(282)&&yes(807)){key(p,"Resume","Resume her walks",()=>play(807),"primary wide");return}
    if(!yes(892)){say(p,"Finish the current visit before she sets off again.");return}
    const a=box(p,"Clock");
    ["6 hours","1 day","7 days","30 days"].forEach((s,j)=>{
      key(a,"Time"+j,"+ "+s,()=>play(892+j),j===0?"primary":"control").disabled=!yes(892+j);
    });
    const rem=360-read(437),q=read(433),end=(q>>2)*365+[91,182,274,q===15?366:365][q%4];
    say(p,"Next watch in "+Math.floor(rem/60)+"h "+pad(rem%60)+"m. Next letter on day "+end+".");
    key(p,"Pause","Pause her walks",()=>play(807),"quiet");
  }
  function home(){
    const n=read(431),q=read(433),row=box(host,"Home"),art=box(row,"Art"),side=box(row,"Aside");
    const views=["The sill","Negatives","Writing","Tea for two"];
    const c=picture(art,"Window",mini?api.small_frame(58+view):api.frame(58+view),views[view],mini);

    const bar=box(art,"Clock");
    views.forEach((s,j)=>key(bar,"View"+j,s,()=>{view=j;show()},j===view?"primary":"control").setAttribute("aria-pressed",String(j===view)));
    const foot=box(art,"Foot");
    key(foot,"Size",mini?"800 × 480":"416 × 240",()=>{mini=!mini;show()},"quiet");save(foot,c);
    label(side,"Aethelgard   /   "+(q===16?"Last winter":ycSeasons[q%4]+" · Year "+(1+(q>>2))));
    el(side,"h2","yrTitle","Day "+read(432).toLocaleString("en-US")+" of 1,461");
    el(side,"p","yrQuote","“"+(n===5844||n&&at(n-1,17)===turn?voice(n-1):n?text(api.line()).replaceAll("'","’"):"I cut the paper into sixteen pieces. If I write small I can put a whole season on the back of each one.")+"”");
    if(n)label(side,yrActs[at(n-1,6)]+"   /   "+pos(at(n-1,2)));
    clocks(side);
    const ledger=box(host,"Ledger");
    for(const [k,s] of [[438,"Doors crossed"],[439,"Places"],[440,"Revised guesses"],[441,"Cat meetings"],[444,"Braces fitted"],[445,"Garden visits"]]){
      const cell=box(ledger,"Cell");el(cell,"strong","",read(k).toLocaleString("en-US"));el(cell,"span","",s);
    }
    if(!q)say(host,"Every six hours Kas and the cat take their own paths. At the end of each season she keeps one photograph and writes on the back. Touch it and she may try to go back.");
  }
  function walks(){
    const n=read(431);
    if(!n){say(host,"No footprints yet. Give Kas six hours to take her first walk.");clocks(host);return}
    const row=box(host,"Range");
    const prev=key(row,"Prev","‹",()=>move(i-1)),slider=el(row,"input","yrTrack"),next=key(row,"Next","›",()=>move(i+1));
    prev.setAttribute("aria-label","Earlier watch");next.setAttribute("aria-label","Later watch");
    slider.id="yrSeek";slider.type="range";slider.min=0;slider.max=n-1;slider.value=i;
    slider.setAttribute("aria-label","Six-hour watch");
    const run=key(row,"Play","Play",()=>{if(timer){stop();run.textContent="Play"}else{if(i===n-1)i=-1;advance()}});
    const content=box(host,"Walks");
    slider.oninput=()=>move(+slider.value);
    function advance(){
      if(!fresh()||page!==1)return stop();
      move(i+1,true);
      if(i<n-1){run.textContent="Stop";timer=setTimeout(advance,950)}
      else{stop();run.textContent="Play"}
    }
    function move(value,auto=false){
      if(!auto){stop();run.textContent="Play"}
      i=Math.min(n-1,Math.max(0,value));slider.value=i;prev.disabled=i===0;next.disabled=i===n-1;
      content.replaceChildren();
      const v=k=>at(i,k);
      label(content,date(i)+"   /   Watch "+(i+1)+" of "+n);
      const pair=box(content,"Twin");
      for(let who=0;who<2;who++){
        const p=box(pair,"Art"),r=v(who?4:2),name=(who?"Cat":"Kas")+"   /   "+pos(r);
        picture(p,who?"Cat":"Kas",api.year_frame(i,who,cam),name);
        label(p,name);
        const steps=[];
        for(let j=0;j<=v(who?20:10);j++)steps.push(rooms[api.year_path(i,who,j)].code);
        el(p,"div","yrRoute",steps.join("  ›  "));
      }
      const meta=box(content,"Foot");el(meta,"strong","",yrActs[v(6)]+"   /   "+(v(4)===v(2)?"Together":"Apart"));
      key(meta,"Rotate",["NE","SE","SW","NW"][cam]+" · Turn",()=>{cam=(cam+1)%4;move(i)});
      el(content,"p","yrQuote","“"+voice(i)+"”");
      label(content,"Water   /   "+v(8)+" mm expected · "+v(7)+" mm measured   /   "+(v(18)?"First stop here · ":"")+"Heading for "+pos(v(5)));
      const notes=box(content,"Foot");
      key(notes,"Earlier","Previous meeting",()=>{for(let t=i-1;t>=0;t--)if(at(t,2)===at(t,4)){move(t);return}move(0)});
      key(notes,"Later","Next meeting",()=>{for(let t=i+1;t<n;t++)if(at(t,2)===at(t,4)){move(t);return}move(n-1)});
      key(notes,"Last","Latest watch",()=>move(n-1));
    }
    move(i);
  }
  function revisits(){
    const mask=read(434),returns=read(442);
    if(!mask){say(host,"Put a thumbprint on one of Kas’s photographs. If she returns you can hold the two views side by side.");key(host,"Find","Open Glass post",()=>open(2),"primary");return}
    const select=box(host,"Choices");
    if(card<0||!(mask&(1<<card)))for(let q=0;q<16;q++)if(mask&(1<<q)){card=q;break}
    for(let q=0;q<16;q++)if(mask&(1<<q)){
      key(select,"Return"+q,pad(q+1)+" · "+yrCardTitle(q),()=>{card=q;show()},q===card?"primary":"control");
    }
    const first=read(435,card),r=at(first,2);let other=-1;
    if(returns&(1<<card))for(let t=first+1;t<read(431);t++){
      if((at(t,16)&(1<<card))&&at(t,2)===r){other=t;break}
    }
    const head=box(host,"Foot");el(head,"strong","",pos(r));
    key(head,"Pivot",["NE","SE","SW","NW"][cam]+" · Turn",()=>{cam=(cam+1)%4;show()});
    const twin=box(host,"Twin");
    for(const t of [first,other]){
      const pane=box(twin,"Art");
      if(t<0){say(pane,read(431)===5844?"The book closed without a second visit.":"She hasn’t returned to this address since your mark. Let her walk a little longer.");continue}
      picture(pane,t===first?"Then":"Now",api.year_frame(t,0,cam),pos(r));
      label(pane,date(t)+"   /   "+at(t,7)+" mm of water");
      const job=at(t,6),approach=at(t,10),route=approach===0?"Stayed here":approach===1?"One door away":approach+" doors crossed";
      say(pane,yrActs[job]+" · "+(job===4?"":at(t,2)===at(t,4)?"With the cat · ":"Alone · ")+route);
      key(pane,t===first?"Original":"Visit",t===first?"Replay photograph":"Replay return",()=>{i=t;open(1)});
    }
    if(other>=0){
      const a=$("yrThen").getContext("2d"),b=$("yrNow").getContext("2d");
      const old=a.getImageData(0,0,800,480).data,img=b.getImageData(0,0,800,480),d=img.data;
      let count=0;
      for(let j=0;j<d.length;j+=4){
        if(old[j]!==d[j]){
          count++;
          if(contrast){d[j]=255;d[j+1]=163;d[j+2]=83}
        }else if(contrast){d[j]=Math.round(d[j]*.35);d[j+1]=Math.round(d[j+1]*.35);d[j+2]=Math.round(d[j+2]*.35)}
      }
      if(contrast&&count)b.putImageData(img,0,0);
      if(count)key(head,"Changes",contrast?"Original ink":"Show changes",()=>{contrast=!contrast;show()}).setAttribute("aria-pressed",String(contrast));
      if(contrast&&count)say(host,count.toLocaleString("en-US")+" pixels changed in the second exposure, including light and movement.");
      if(!count)say(host,"The two prints match from this angle.");
    }
    if(other>=0)say(host,"Between these two visits, "+(other-first)+" watches passed and Kas revised "+(at(other,13)-at(first,13))+" guesses about water in the city.");
  }
  function show(){
    nav.replaceChildren();host.replaceChildren();
    ["Workroom","Two walks","Glass post · "+read(433),"Returns"].forEach((s,j)=>{
      key(nav,"Tab"+j,s,()=>open(j),j===page?"primary":"quiet").setAttribute("aria-pressed",String(j===page));
    });
    if(!live)label(host,"History   /   Turn "+turn+"   /   Read only");
    if(page===0)home();else if(page===1)walks();
    else if(page===2)yrCards(box(host,"Cards"),card,q=>play(896+q),t=>{i=t;open(1)},live);
    else revisits();
  }
  popup.addEventListener("close",stop,{once:true});show();popup.scrollTop=0;
}
