// A die with three teeth. The lock is checked independently in the native
// engine. Only the recorded first delivery from each circuit counts.
function openCuts(){
  if(popup.open||read(205)!==65535||read(154)||f(2048))return;
  const district=d=>districts[d],root=make("div","dieBox"),plate=make("canvas","dieKey");
  const note=make("div","dieFace"),list=make("div","dieList"),bar=make("div","dieBar");
  // Read-only from History, even at the latest turn.
  const fixed=tab==="past"||read(4)!==read(5);
  const rows=districts.map((name,d)=>{
    const i=read(227,d),dur=i-api.episode(i,85)+1,wait=api.episode(i,101),r=api.episode(i,77);
    return {name,d,i,dur,wait,r};
  }).sort((a,b)=>a.i-b.i);
  let heading=0;
  modal("The seventeenth light");popup.className="afterlight";
  plate.width=1380;plate.height=258;plate.setAttribute("role","img");
  note.append(plate,bar);root.append(note,list);body.append(root);
  const ctx=plate.getContext("2d"),light="#eee8d6",ochre="#ffa16d",black="#131511";
  function key(n){
    ctx.fillStyle=black;ctx.fillRect(0,0,1380,258);
    function rect(x,y,w,h,c=light){ctx.fillStyle=c;ctx.fillRect(x,y,w,h)}
    function ring(x,y,r,width,c=light){ctx.beginPath();ctx.arc(x,y,r,0,Math.PI*2);ctx.strokeStyle=c;ctx.lineWidth=width;ctx.stroke()}
    const on=n===3;
    ring(157,120,91,4,on?ochre:light);ring(157,120,72,12);ring(157,120,46,3);
    rect(249,87,1012,48);rect(250,94,1012,5,black);rect(1257,91,12,38);
    for(let j=0;j<16;j++){
      const a=j*Math.PI/8-Math.PI/2;
      ring(157+Math.cos(a)*59,120+Math.sin(a)*59,4,3,ochre);
    }
    for(let j=0;j<3;j++){
      const x=374+j*305,d=read(225,j),lit=d>=0,c=lit?ochre:"#77786b";
      rect(x,130,200,52,lit?light:"#34362e");
      for(let i=0;i<4;i++){
        rect(x+i*50,159,47,lit?((d>>i)&1?65:23):23,lit?light:"#34362e");
        if(lit)rect(x+i*50+15,146,16,6,(d>>i)&1?black:ochre);
      }
      ctx.font="bold 32px monospace";ctx.fillStyle=c;ctx.textAlign="center";
      ctx.fillText(lit?district(d).toUpperCase():["I","II","III"][j],x+99,60);
    }
    plate.setAttribute("aria-label","Key with "+n+" of 3 teeth cut. "+Array.from({length:n},(_,j)=>district(read(225,j))).join(", "));
  }
  function stampCut(cmd){
    if(!yes(cmd))return;
    go(cmd);
    if(!popup.open||read(154)||f(2048))return;
    refresh();popup.scrollTop=0;body.scrollTop=0;
  }
  function showTable(){
    list.replaceChildren();
    const n=read(220),picked=Array.from({length:n},(_,j)=>read(225,j));
    const order=[...rows].sort((a,b)=>heading===0?a.name.localeCompare(b.name):heading===1?a.i-b.i:
      heading===2?b.dur-a.dur||a.i-b.i:b.wait-a.wait||a.i-b.i);
    const head=make("div","dieRow dieHead");
    ["District","Step","Trip","Wait"].forEach((name,k)=>{
      const h=button(name+(heading===k?(k<2?" ↑":" ↓"):""),()=>{heading=k;showTable()},"quiet");
      h.id="dieSort"+k;h.title="Sort by "+name.toLowerCase();head.append(h);
    });
    list.append(head);
    for(const a of order){
      const choice=button("",()=>stampCut(786+a.d),"dieRow dieOption");
      choice.dataset.district=a.d;
      const used=picked.indexOf(a.d);
      choice.disabled=fixed||used>=0||!yes(786+a.d);
      choice.append(make("span","",used>=0?"✓ "+a.name:a.name),
        make("span","",String(a.i+1)),make("span","",a.dur+" h"),make("span","",a.wait+" h"));
      list.append(choice);
    }
  }
  function refresh(){
    const n=read(220),done=read(222),attempt=read(224);key(n);
    const group=(s,...els)=>{const el=make('div',s);el.append(...els);return el};
    const title=s=>make("h3","",s),line=s=>make("p","",s);
    const tag=make("span","dieTag",done?"The seventeenth light":n===3?"A key of their own":"Cut "+(n+1)+" of 3");
    bar.replaceChildren(tag);list.replaceChildren();root.classList.toggle('dieShort',n===3);
    if(done){
      const r=read(223),count=read(226);
      bar.append(title(["","A place of their own","Your side of the glass","A little piece of night"][done]));
      const voice=["","“Eight took one end of the blanket. I took the other. Between us, in the tent we made, a star as big as a dinner plate. You’ll have to take my word for it.”",
        "“I meant to show you outside. But the only picture I have of it is a thumbprint. Will you settle for that?”",
        "“I heard you ask. I remember what happened when I drew the shutter. I’m keeping this little piece of night.”"][done];
      bar.append(line(voice),make("p","dieTag",rooms[r].code+"  /  "+rooms[r].name),line(
        (done===2?"She opened a slit in the shade for you.":"They turned the slit in the shade toward the wall.")+
        " Kas may return here when she wants to be still. "+(count?"She’s sat with the lamp "+(count===1?"once.":count+" times."):"She hasn’t come back yet.")));
      if(count){
        const i=(()=>{for(let j=read(181)-1;j>=read(211);j--)if(api.episode(j,4)===9&&api.episode(j,17))return j;return -1})();
        if(i>=0)bar.append(button("See her last visit",()=>{
          popup.addEventListener("close",()=>openFootsteps(i),{once:true});popup.close();
        },"control wide"));
      }
    }else if(n===3){
      bar.append(title("Who gets to look?"),line("“It’s a very small hole,” Eight said. “There’s room for one more star. Shall we leave it where the person on the other side can see?”"),
        line("You can ask Kas for a window. She remembers the times she asked for privacy. Your answer stays in this story."));
      if(!fixed)bar.append(group("diePair",button("Leave the light to them",()=>stampCut(766),"primary"),button("Ask for a window",()=>stampCut(767),"control")));
    }else{
      bar.append(title(["Find the first light.","Find the longest trip.","Where did it wait the longest?"][n]),
        line(["Pick the district whose first reply reached home earliest.","Of the districts left, choose the longest round trip. Include the time it waited.","From those left, choose the district where it waited the most hours for Kas."][n]));
      if(attempt>=0){
        const a=rows.find(o=>o.d===attempt);
        bar.append(make("p","dieTag",a.name+" caught on the tooth. Try another."));
      }
      bar.append(make("p","dieFine","Only the first reply from each district counts. For ties, take the earlier step. Tap a heading to sort the slips."));
      showTable();
    }
    if(fixed)bar.append(make("p","dieTag","Return to Live to turn the key."));
  }
  refresh();
}
