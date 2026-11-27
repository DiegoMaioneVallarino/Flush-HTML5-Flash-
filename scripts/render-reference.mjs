// Independent CPU reference for the opaque A01 workload. No npm dependencies.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { deflateSync, inflateSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';
import { rectAt } from '../apps/playground/common/scene.mjs';
export const fixture = JSON.parse(readFileSync(new URL('../fixtures/lab/escena-base.json', import.meta.url), 'utf8'));
export const referencePath = fileURLToPath(new URL('../tests/referencia/escena-base.png', import.meta.url));
const sig = Buffer.from([137,80,78,71,13,10,26,10]);
const rgb = hex => Buffer.from(hex.slice(1)+'ff','hex');
export function referencePixels(count=fixture.defaultCount,frame=0,animated=false) {
  if(!fixture.counts.includes(count)||!Number.isInteger(frame)||frame<0||frame>0xffffffff) throw Error('Invalid fixture parameters');
  const {width,height}=fixture, pixels=Buffer.alloc(width*height*4);
  pixels.fill(rgb(fixture.background));
  for(let i=0;i<count;i++) {
    const r=rectAt(i,frame,animated,fixture), color=rgb(fixture.palette[r.color]);
    for(let y=r.y;y<r.y+r.h;y++) pixels.fill(color,(y*width+r.x)*4,(y*width+r.x+r.w)*4);
  }
  return {width,height,pixels};
}
function crc32(b){let c=0xffffffff;for(const v of b){c^=v;for(let i=0;i<8;i++)c=(c>>>1)^((c&1)?0xedb88320:0);}return (c^0xffffffff)>>>0;}
function chunk(name,data){const type=Buffer.from(name), len=Buffer.alloc(4), crc=Buffer.alloc(4);len.writeUInt32BE(data.length);crc.writeUInt32BE(crc32(Buffer.concat([type,data])));return Buffer.concat([len,type,data,crc]);}
export function encodePng({width,height,pixels}){
  const ihdr=Buffer.alloc(13);ihdr.writeUInt32BE(width,0);ihdr.writeUInt32BE(height,4);ihdr[8]=8;ihdr[9]=6;
  const stride=width*4, scan=Buffer.alloc((stride+1)*height);
  for(let y=0;y<height;y++)pixels.copy(scan,y*(stride+1)+1,y*stride,(y+1)*stride);
  return Buffer.concat([sig,chunk('IHDR',ihdr),chunk('sRGB',Buffer.from([0])),chunk('IDAT',deflateSync(scan)),chunk('IEND',Buffer.alloc(0))]);
}
// Decode only the RGBA8, non-interlaced reference subset; compare decoded pixels, not compression bytes.
export function decodePng(data){
  if(!data.subarray(0,8).equals(sig))throw Error('Invalid PNG signature');let pos=8,width=0,height=0,ended=false,header=false;const idat=[];
  while(pos+12<=data.length){const len=data.readUInt32BE(pos),end=pos+12+len;if(end>data.length)throw Error('Truncated PNG');const type=data.toString('ascii',pos+4,pos+8),body=data.subarray(pos+8,end-4);if(crc32(data.subarray(pos+4,end-4))!==data.readUInt32BE(end-4))throw Error('PNG CRC mismatch');pos=end;
    if(type==='IHDR'){if(header||len!==13||body[8]!==8||body[9]!==6||body[10]||body[11]||body[12])throw Error('Unsupported PNG format');width=body.readUInt32BE(0);height=body.readUInt32BE(4);if(!width||!height||width*height>16777216)throw Error('PNG size limit');header=true;}
    if(type==='IDAT')idat.push(body);if(type==='IEND'){ended=true;break;}
  }
  if(!ended||!header||!idat.length||pos!==data.length)throw Error('Incomplete PNG');
  const stride=width*4,expected=(stride+1)*height, scan=inflateSync(Buffer.concat(idat),{maxOutputLength:expected});if(scan.length!==expected)throw Error('Wrong PNG scanline size');const pixels=Buffer.alloc(stride*height);
  const paeth=(a,b,c)=>{const p=a+b-c,pa=Math.abs(p-a),pb=Math.abs(p-b),pc=Math.abs(p-c);return pa<=pb&&pa<=pc?a:pb<=pc?b:c;};
  for(let y=0;y<height;y++){const f=scan[y*(stride+1)];if(f>4)throw Error('Invalid PNG filter');for(let x=0;x<stride;x++){const k=y*stride+x,a=x>=4?pixels[k-4]:0,b=y?pixels[k-stride]:0,c=y&&x>=4?pixels[k-stride-4]:0;pixels[k]=(scan[y*(stride+1)+x+1]+[0,a,b,Math.floor((a+b)/2),paeth(a,b,c)][f])&255;}}
  return {width,height,pixels};
}
export function compare(actual,expected){if(actual.width!==expected.width||actual.height!==expected.height)throw Error('Dimensions differ');let mismatches=0,first=-1;for(let i=0;i<expected.pixels.length;i+=4){if(actual.pixels.readUInt32BE(i)!==expected.pixels.readUInt32BE(i)){mismatches++;if(first<0)first=i/4;}}return {mismatches,first};}
if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  const [mode,path,count,frame,motion]=process.argv.slice(2);
  const expected=referencePixels(count===undefined?undefined:Number(count),frame===undefined?0:Number(frame),motion==='animated');
  if(mode==='--write-reference'){if(path)throw Error('No extra arguments for reference');mkdirSync(dirname(referencePath),{recursive:true});writeFileSync(referencePath,encodePng(expected));console.log('Wrote independent A01 reference:',referencePath);}
  else if(mode==='--compare'||!mode){const actual=decodePng(readFileSync(path||referencePath)),r=compare(actual,expected);console.log(JSON.stringify({width:expected.width,height:expected.height,...r}));if(r.mismatches)process.exitCode=1;}
  else throw Error('Usage: node scripts/render-reference.mjs [--write-reference | --compare path [count] [frame] [static|animated]]');
}
