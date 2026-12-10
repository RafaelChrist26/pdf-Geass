import {test} from 'node:test';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
test('no two tracked files differ only by letter case (breaks Windows checkouts)',()=>{
 const seen=new Map(),clash=[];
 for(const f of execFileSync('git',['ls-files'],{encoding:'utf8'}).split('\n').filter(Boolean)){
  const k=f.toLowerCase();if(seen.has(k)&&seen.get(k)!==f)clash.push([seen.get(k),f]);seen.set(k,f)}
 assert.deepEqual(clash,[]);
});
test('no ui module imports a sibling with different casing',()=>{
 const files=new Set(execFileSync('git',['ls-files','ui'],{encoding:'utf8'}).split('\n').filter(Boolean).map(f=>f.slice(3).replace(/\.(tsx?|css)$/,'')));
 const lower=new Map([...files].map(f=>[f.toLowerCase(),f]));
 const bad=[];
 for(const f of execFileSync('git',['ls-files','ui'],{encoding:'utf8'}).split('\n').filter(x=>/\.tsx?$/.test(x))){
  const src=execFileSync('cat',[f],{encoding:'utf8'});
  for(const m of src.matchAll(/from '\.\/([A-Za-z0-9_-]+)'/g))if(lower.has(m[1].toLowerCase())&&lower.get(m[1].toLowerCase())!==m[1])bad.push(f+' -> '+m[1]);
 }
 assert.deepEqual(bad,[]);
});
