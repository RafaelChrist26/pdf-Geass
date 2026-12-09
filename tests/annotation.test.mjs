import {test} from 'node:test';
import assert from 'node:assert/strict';
import {initial,append,undo,redo,saved,dirty,project,unproject} from '../ui/history.ts';
test('undo and redo whole gestures across pages; branching invalidates redo',()=>{
 let h=initial(); const a={id:'a',page:0}, b={id:'b',page:1};
 h=append(h,[a,b]);assert.deepEqual(h.current,[a,b]);assert.equal(dirty(h),true);
 h=saved(h);assert.equal(dirty(h),false);h=undo(h);assert.deepEqual(h.current,[]);
 h=redo(h);assert.equal(dirty(h),false);h=append(undo(h),[b]);assert.deepEqual(redo(h).current,[b]);assert.equal(dirty(h),true);
});
test('normalized and PDF points round-trip for each page rotation',()=>{
 for(const g of [[[20,330],[220,330],[20,30]],[[20,30],[20,330],[220,30]],[[220,30],[20,30],[220,330]],[[220,330],[220,30],[20,330]]]){
  const point=[.3,.7], other=project(g,unproject(g,point));assert.ok(other.every((v,i)=>Math.abs(v-point[i])<1e-9));
 }
});
