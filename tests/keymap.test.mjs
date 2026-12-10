import {test} from 'node:test';
import assert from 'node:assert/strict';
import {matchCommand,keymap,label} from '../ui/commands.ts';
const k=(key,o={})=>({key,code:o.code??'',ctrlKey:!!o.ctrl,metaKey:false,shiftKey:!!o.shift,altKey:!!o.alt});
test('manual shortcuts map to commands',()=>{
 for(const [e,cmd] of [[k('o',{ctrl:1}),'open'],[k('s',{ctrl:1}),'save'],[k('z',{ctrl:1}),'undo'],[k('y',{ctrl:1}),'redo'],[k('z',{ctrl:1,shift:1}),'redo'],
  [k('f',{ctrl:1}),'find'],[k('F3'),'nextHit'],[k('F3',{shift:1}),'prevHit'],[k('0',{ctrl:1}),'fitPage'],[k('1',{ctrl:1}),'actualSize'],[k('2',{ctrl:1}),'fitWidth'],
  [k('Home'),'firstPage'],[k('End'),'lastPage'],[k('ArrowRight',{ctrl:1}),'nextPage'],[k('ArrowLeft',{ctrl:1}),'prevPage'],[k('N',{ctrl:1,shift:1}),'goToPage'],
  [k('k',{ctrl:1}),'prefs'],[k('P',{ctrl:1,shift:1}),'palette'],[k('t',{ctrl:1}),'thumbnails'],[k('m',{ctrl:1}),'comments'],[k('`',{ctrl:1}),'properties'],[k('w',{ctrl:1}),'closeDoc'],
  [k('+',{ctrl:1,shift:1}),'zoomIn'],[k('Add',{ctrl:1,code:'NumpadAdd'}),'zoomIn'],[k('Subtract',{ctrl:1,code:'NumpadSubtract'}),'zoomOut']])
  assert.equal(matchCommand(e,false),cmd,cmd)
});
test('plain keys and unrelated chords do nothing',()=>{
 assert.equal(matchCommand(k('o'),false),null);
 assert.equal(matchCommand(k('7',{ctrl:1,alt:1}),false),null,'Ctrl+Alt+digit stays with user pins');
 assert.equal(matchCommand(k('k',{ctrl:1,shift:1}),false),null);
});
test('text fields keep undo, redo and navigation keys',()=>{
 for(const e of [k('z',{ctrl:1}),k('y',{ctrl:1}),k('Home'),k('End'),k('ArrowRight',{ctrl:1}),k('F3')])assert.equal(matchCommand(e,true),null);
 assert.equal(matchCommand(k('s',{ctrl:1}),true),'save');
});
test('no chord is claimed by two commands',()=>{
 const seen=new Map();
 for(const m of keymap)for(const c of m.chords){const id=label(c)+(c.code??'');assert.ok(!seen.has(id)||seen.get(id)===m.cmd,id);seen.set(id,m.cmd)}
});
