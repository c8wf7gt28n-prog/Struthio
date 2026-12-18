// The same table, two histories. No invented photographs or inventory grants.
module.exports=function(g){
 const fs=require("node:fs"),assert=require("node:assert/strict");
 const mem=new Uint8Array(g.memory.buffer),start=fs.readFileSync("build/The-Night-Rounds.whs");
 const read=(k,i=0)=>g.readout(k,i);
 const play=c=>assert.equal(g.play(c),1,"inner command "+c);
 function save(name){
   const n=g.encode(),bytes=Buffer.from(mem.slice(g.savebuf(),g.savebuf()+n)),hash=g.digest();
   assert.equal(g.decode(n),1);assert.equal(g.digest(),hash);
   fs.writeFileSync("build/"+name+".whs",bytes);
   console.log(name,"step",read(364),"stage",read(362),"verdict",read(372),"rooms",read(389),"revisions",read(415));
 }
 const begin=()=>{mem.set(start,g.savebuf());assert.equal(g.decode(start.length),1);play(880)};
 begin();save("The-Inner-Life");
 let count=0;
 while(!read(372)){
    assert(++count<135);
    if(read(366)){
       const q=read(366);
       save(["","A-Pipe-Could-Do-That","Three-Photographs","The-White-Lie"][q]);
       const x=q===1?read(376):1+[0,1,2].find(i=>read(374,i)===read(400,read(375)));
       assert(x>=1&&x<=3);play(880+x);
    }else play(816);
 }
 assert.equal(read(372),1);play(817);save("The-Other-Chair");
 begin();play(1024+12*1440);assert.equal(read(372),2);save("From-This-Side");
};
