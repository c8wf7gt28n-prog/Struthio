// Run after make html. Replay the fourth anniversary and save the player's
// tea portrait directly from the untouched one-bit framebuffer.
"use strict";
const fs=require("node:fs"),path=require("node:path"),zlib=require("node:zlib");
const file=name=>path.resolve(__dirname,"..",name);
const read=name=>fs.readFileSync(file(name));
const game=new WebAssembly.Instance(new WebAssembly.Module(read("build/watch.wasm"))).exports;
const mem=new Uint8Array(game.memory.buffer);
const tape=read("build/Four-Years.whs"),plates=read("assets/ink.pak");
if(plates.length!==345*48000)throw Error("Incomplete ink pack");
mem.set(plates,game.plates_buf());
game.new_game();
mem.set(tape,game.savebuf());
if(game.decode(tape.length)!==1||game.readout(430,0)!==1||
   game.readout(432,0)!==1461||game.readout(433,0)!==16)
  throw Error("Expected the fourth anniversary with sixteen photographs");
const frame=game.frame(61);
if(!frame)throw Error("Missing tea portrait");

// The palette indices already match PNG's high-bit-first order. Prepend
// filter byte zero to each row, keeping the original 48,000 bytes intact.
const rows=Buffer.alloc(480*101);
for(let y=0;y<480;y++){
  const start=frame+100*y;
  rows.set(mem.subarray(start,start+100),101*y+1);
}
function u32(n){
  const out=Buffer.alloc(4);
  out.writeUInt32BE(n>>>0);
  return out;
}
function chunk(name,data){
  const body=Buffer.concat([Buffer.from(name),data]);
  let crc=-1;
  for(const b of body){
    crc^=b;
    for(let i=0;i<8;i++)crc=(crc>>>1)^((crc&1)?0xedb88320:0);
  }
  return Buffer.concat([u32(data.length),body,u32(~crc)]);
}
const png=Buffer.concat([
  Buffer.from("89504e470d0a1a0a","hex"),
  chunk("IHDR",Buffer.concat([u32(800),u32(480),Buffer.from([1,3,0,0,0])])),
  chunk("PLTE",Buffer.from([244,240,226,4,5,4])),
  chunk("IDAT",zlib.deflateSync(rows,{level:9})),
  chunk("IEND",Buffer.alloc(0))
]);
fs.writeFileSync(file("build/Four-Years.png"),png);
console.log("build/Four-Years.png",png.length,"bytes");
