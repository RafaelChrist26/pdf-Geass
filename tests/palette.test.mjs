import test from 'node:test';import assert from 'node:assert/strict';
import {paletteActions} from '../ui/preferences.ts';
test('palette narrows translated command names and never dispatches arbitrary input',()=>{
 const label=a=>a==='text'?'Ekspor teks':a;
 assert.deepEqual(paletteActions('  TEKS ',label),['text']);
 assert.deepEqual(paletteActions('anything.not.registered',label),[]);
});