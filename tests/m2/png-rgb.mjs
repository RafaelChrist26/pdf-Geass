import {readFile} from 'node:fs/promises';
import {createCanvas,loadImage} from '@napi-rs/canvas';
import {createHash} from 'node:crypto';
const image=await loadImage(await readFile(process.argv[2])),c=createCanvas(image.width,image.height),ctx=c.getContext('2d');ctx.drawImage(image,0,0);
const data=ctx.getImageData(0,0,c.width,c.height).data,rgb=Buffer.alloc(c.width*c.height*3);
for(let i=0,j=0;i<data.length;i+=4){rgb[j++]=data[i];rgb[j++]=data[i+1];rgb[j++]=data[i+2]}
console.log(JSON.stringify([c.width,c.height,createHash('sha256').update(rgb).digest('hex')]));
