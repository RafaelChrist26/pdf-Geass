import {test} from 'node:test';
import assert from 'node:assert/strict';
import {visiblePages,thumbnailSize} from '../ui/thumbnail.ts';
test('long documents only request visible pages plus one neighbor',()=>{
 assert.deepEqual(visiblePages(10000,2000,200,100),[19,20,21,22]);
 assert.deepEqual(visiblePages(3,0,500,100),[0,1,2]);
});
test('thumbnail fits either orientation without stretching',()=>{
 assert.deepEqual(thumbnailSize(200,400),[48,96]);
 assert.deepEqual(thumbnailSize(300,200),[96,64]);
});
