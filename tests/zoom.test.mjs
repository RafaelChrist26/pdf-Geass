import {test} from 'node:test';
import assert from 'node:assert/strict';
import {scaleFor,stepZoom} from '../ui/zoom.ts';
test('100% maps points to CSS pixels and steps are bounded',()=>{
 assert.equal(scaleFor(1,200,300,100,100),96/72);
 assert.equal(stepZoom(4,1),4);assert.equal(stepZoom(.25,-1),.25);
 assert.equal(stepZoom(1,1),1.25);
});
test('fit uses rotated display bounds and follows resize',()=>{
 assert.equal(scaleFor('width',300,200,150,75),.5);
 assert.equal(scaleFor('page',300,200,150,75),.375);
 assert.equal(scaleFor('page',300,200,300,200),1);
});
