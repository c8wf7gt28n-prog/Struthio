// Probe: how much smaller would the word book's one-bit PNGs be at zlib level 9?
const fs=require('node:fs'),z=require('node:zlib');
const html=fs.readFileSync(process.argv[2],'utf8');
const m=html.match(/pictures=(\[[^\]]*\])/);
const pics=JSON.parse(m[1]);
let before=0,after=0,afterRaw=0;
function crc(buf){let c=-1;for(const x of buf){c^=x;for(let i=0;i<8;i++)c=(c&1)?(c>>>1)^0xedb88320:c>>>1}return ~c>>>0}
for(const b64 of pics){
  const png=Buffer.from(b64,'base64');before+=png.length;
  // parse chunks
  let off=8,idat=[];
  while(off<png.length){const len=png.readUInt32BE(off),type=png.toString('ascii',off+4,off+8);if(type==='IDAT')idat.push(png.subarray(off+8,off+8+len));off+=12+len}
  const raw=z.inflateSync(Buffer.concat(idat));
  const best=z.deflateSync(raw,{level:9,memLevel:9,strategy:z.constants.Z_DEFAULT_STRATEGY});
  after+=png.length-Buffer.concat(idat).length+best.length;
}
const zipBefore=z.deflateRawSync(Buffer.from(html),{level:9}).length;
console.log('pictures',pics.length,'png bytes',before,'-> level9',after,'saving',before-after);
console.log('html raw',html.length,'html deflated',zipBefore);
