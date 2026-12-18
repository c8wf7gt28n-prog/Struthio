/* All statistics, links, and recommendations are computed *after* applying
   the selected turn's gates. A book read early must not learn anything
   about later events, even from the relative order of search results. */
function inkIndex(words,papers,readings,additions,notes){
  const bases=new Map(),df=new Map(),seen=new Map();
  const tokens=s=>s.normalize("NFKC").replace(/[’‘]/g,"'").toLowerCase().match(/[a-z]+(?:'[a-z]+)*/g)||[];
  const stop=new Set(tokens("the a an it its was is i i'd i've i'm he'll i'll his her hers mine your you'll you've you're he she'd we would should could must might can need them then now has with have been had will won't don't can't did didn't isn't aren't could couldn't would how one all as also which what my this these that and there they from here but no of by to do so up over down me at on for you about myself be or if am was in who their she after before into out are go two first last little other through us put just there where when want once while each same like very made make took got going came well till still off more only some enough again said never next keep get back"));
  for(const w of words)for(const f of w.forms)if(!f.includes(" ")&&!bases.has(f))bases.set(f,w.word);
  function terms(s){return tokens(s).filter(t=>t.length>2&&!stop.has(t)).map(t=>bases.get(t)||t)}
  const countWords=s=>{const m=new Map();for(const t of terms(s))m.set(t,1+(m.get(t)||0));return m};
  function index(id,s){
    const bag=countWords(s);seen.set(id,bag);
    for(const t of bag.keys())df.set(t,(df.get(t)||0)+1);
  }
  for(const w of words)index(w.id,[w.word,w.word,w.meaning,w.line,w.note,...additions(w)].join(" "));
  for(const r of readings)index(r.id,r.title+" "+r.line+" "+r.note);
  for(const p of papers)index(p.id,[p.title,p.body,p.reply].join(" "));
  const idf=t=>Math.log(1+(seen.size+.5)/((df.get(t)||0)+.5));
  function vector(bag){
    const v=new Map();let square=0;
    for(const [t,n] of bag){const x=(1+Math.log(n))*idf(t);v.set(t,x);square+=x*x}
    const len=Math.sqrt(square);
    for(const [t,n] of v)v.set(t,n/len);
    return v;
  }
  const vec=s=>vector(countWords(s));
  for(const [id,bag] of seen)seen.set(id,vector(bag));
  function overlap(a,b){
    let sum=0;for(const [t,x] of a)sum+=x*(b.get(t)||0);return sum;
  }
  function likeness(a,b){return overlap(seen.get(a)||[],seen.get(b)||new Map())}
  const margins=notes.map(vec);
  function recall(v){
    let value=0;
    for(let j=0;j<margins.length;j++)value+=overlap(v,margins[j])*Math.pow(.78,j);
    return value;
  }
  function near(id){
    const source=seen.get(id),ranked=[];
    if(!source)return ranked;
    for(const r of readings){
      if(r.id===id)continue;
      const direct=r.first===id||r.second===id;
      const v=seen.get(r.id),cos=overlap(source,v);
      const weight=cos+.25*(likeness(r.first,id)+likeness(r.second,id));
      if(!direct&&weight<.045)continue;
      ranked.push({r,direct,value:weight+(direct?2:0)+.16*recall(v)});
    }
    ranked.sort((a,b)=>b.value-a.value);
    return ranked.map(x=>x.r);
  }
  // Maximal marginal relevance. Consider only actual authored combinations,
  // never a made-up sentence assembled from the player's writing.
  function choose(drafts,source,trail,keep,stage){
    const anchor=seen.get(source),recent=trail.slice(-9).reverse().map(l=>({v:vec(l.s),part:l.part}));
    const written=Array.from(keep).slice(-12).map(vec);
    let best=null,bid=-Infinity;
    for(const d of drafts){
      if(keep.has(d.s)||trail.some(x=>x.s===d.s))continue;
      const bag=vec(d.s);
      let fit=1.65*recall(bag)+.32*overlap(bag,anchor);
      const cadence=[.26,.22,.07,.14,.18,.22];
      fit+=d.part[0]===stage?.19:cadence[d.part[0]]*.25;
      // The verb is shared by all alternatives. Keep the distinctive
      // image and avoid repeating the same turn of phrase or sentence end.
      for(let k=0;k<recent.length;k++){
        const last=recent[k],reuse=d.part.map((p,j)=>p===last.part[j]?1:0);
        fit-=Math.pow(.52,k)*(.12*reuse[0]+.25*reuse[1]+.34*reuse[2]+.33*overlap(bag,last.v));
      }
      for(const v of written)fit-=.15*overlap(bag,v);
      const score=Math.round(fit*100000);
      if(score>bid){bid=score;best=d}
    }
    return best;
  }
  function matches(id,query){
    const bag=seen.get(id),parts=terms(query);
    return !!bag&&parts.length>1&&parts.every(t=>bag.has(t));
  }
  return {near,choose,matches};
}
