import test from 'node:test';
import assert from 'node:assert/strict';
import {LoadingProgress} from '../dist/loading-progress.mjs';
test('loading follows received bytes, reserving completion for scene readiness',()=>{
 const p=new LoadingProgress();assert.equal(p.value(),0);
 assert.equal(p.engineBytes(50,100),15);assert.equal(p.engineBytes(100,100),30);
 p.engineReady();
 assert.equal(p.assets({received:25,total:100}),46);
 assert.equal(p.assets({received:100,total:100}),95);
 assert.equal(p.value(),95);assert.equal(p.ready(),100);
});
test('menu images cannot advance the scene phase before engine initialization',()=>{
 const p=new LoadingProgress();p.assets({received:500,total:500});assert.equal(p.value(),0);
 assert.equal(p.engineBytes(10,100),3);assert.equal(p.engineReady(),30);
});
test('newly discovered dependencies and retry byte counts never fake completion',()=>{
 const p=new LoadingProgress();p.engineReady();p.assets({received:50,total:100});
 const before=p.value();assert.equal(p.assets({received:50,total:200}),before);
 assert.equal(p.assets({received:0,total:200}),before);
 assert.equal(p.engineBytes(1,0),before);assert.ok(p.value()<100);
 p.ready();p.restart();assert.equal(p.value(),30);assert.equal(p.complete,false);
});
