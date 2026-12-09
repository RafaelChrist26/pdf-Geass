import test from 'node:test';import assert from 'node:assert/strict';
import {defaults,restore,bind,lookup} from '../ui/preferences.ts';
test('persist only validated versioned choices; reset malformed profiles',()=>{
 const p=bind({...defaults,lang:'id',theme:'dark',pins:['text']},'text','7');
 assert.deepEqual(restore(JSON.stringify({...p,password:'secret',document:'/private'})),p);
 assert.deepEqual(restore('broken'),defaults);assert.deepEqual(restore('{"version":99}'),defaults);
 assert.throws(()=>bind(bind(p,'png','9'),'compare','9'));
 assert.equal(lookup(p,{key:'7',ctrlKey:true,altKey:true,shiftKey:false,metaKey:false},false),'text');
 assert.equal(lookup(p,{key:'7',ctrlKey:true,altKey:true},true),null);
});