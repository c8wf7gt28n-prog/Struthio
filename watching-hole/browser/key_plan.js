/* Collapse ordinary door walks between benches to their exact edge counts.
 * Every action costs one command. Workshop operations are evaluated by the
 * pure transition exported by C. Hypothetical travel does not enter a tape. */
function buildKeyPlan(game,adjacency){
  const sites=[0,12,6,15],count=4*625*9,origin=66*4;
  const routeTrees=sites.map(dest=>{
    const dist=new Int16Array(adjacency.length).fill(-1),next=new Int16Array(adjacency.length).fill(-1);
    const queue=[dest];dist[dest]=0;
    for(const a of queue)for(const b of adjacency[a]){
      if(dist[b]!==-1)continue;
      if(!adjacency[b].includes(a))throw Error("One-way passage in workshop route");
      next[b]=a;dist[b]=dist[a]+1;queue.push(b);
    }
    return {dist,next};
  });
  function path(r,s){
    if(!routeTrees[s]||!(routeTrees[s].dist[r]>=0))return [];
    const p=[r];
    while(r!==sites[s]){r=routeTrees[s].next[r];p.push(r)}
    return p;
  }
  const seen=new Uint8Array(count),states=[origin],incoming=Array(count),price=new Uint16Array(count).fill(65535);
  const action=new Int16Array(count).fill(-1),bins=[];
  let edges=0,terminals=0;
  function add(a,b,command,cost){
    if(b<0||b>=count||cost<1)throw Error("Invalid key edge");
    (incoming[b]??=[]).push([a,command,cost]);edges++;
    if(!seen[b]){seen[b]=1;states.push(b)}
  }
  seen[origin]=1;
  for(const a of states){
    const s=a%4,v=a>>2;
    for(let c=841;c<=854;c++){
      const w=game.key_try(v,s,c);
      if(w>=0)add(a,w*4+s,c,1);
    }
    for(let t=0;t<4;t++)if(t!==s)add(a,4*v+t,872+t,routeTrees[t].dist[sites[s]]);
    if(v>=5000){price[a]=0;(bins[0]??=[]).push(a);terminals++}
  }
  // Reverse multi-source Dijkstra with integer distance buckets. One
  // complete pass supplies hints even after arbitrary drops and detours.
  for(let k=0;k<bins.length;k++)for(const b of bins[k]||[]){
    if(price[b]!==k)continue;
    for(const [a,cmd,cost] of incoming[b]||[]){
      const candidate=k+cost;
      if(candidate<price[a]){
        price[a]=candidate;action[a]=cmd;(bins[candidate]??=[]).push(a);
      }else if(candidate===price[a]&&cmd<action[a])action[a]=cmd;
    }
  }
  function next(v,r){
    if(v>=5000)return {left:0,command:-1,walk:[]};
    let left=65535,command=-1,walk=[];
    for(let s=0;s<4;s++){
      const d=routeTrees[s].dist[r],n=4*v+s;
      if(d<0||!seen[n]||price[n]+d>left)continue;
      const newCmd=d?872+s:action[n];
      if(price[n]+d===left&&newCmd>=command)continue;
      left=price[n]+d;command=newCmd;
      walk=command>=872?path(r,command-872).slice(1):[];
    }
    return {command,left,walk};
  }
  const unreachable=states.filter(a=>price[a]===65535).length;
  if(unreachable)throw Error("Unfinishable workshop arrangement");
  return {next,path,sites,states,price,action,edges,terminals,unreachable};
}
