import test from 'node:test';import assert from 'node:assert/strict';import {restoreRecipe} from '../ui/recipe.ts';
test('recipe keeps only a known operation, never file paths or a replay queue',()=>{
 assert.equal(restoreRecipe('{"v":1,"op":"sanitize","inputs":["private.pdf"]}'),'sanitize');assert.equal(restoreRecipe('{"v":2,"op":"delete"}'),'compress');assert.equal(restoreRecipe('x'),'compress');
});
