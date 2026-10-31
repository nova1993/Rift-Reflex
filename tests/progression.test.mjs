import assert from 'node:assert/strict';
import {BUILD_MODE,readProfile,cleanProfile,applyResult,importProfile,exportProfile} from '../dist/progression.mjs';
const result=(stage=0,extra={})=>({id:'run-'+stage,profile:'release-preview',patch:'16.21',champion:'Ekko',tier:0,stage,hits:0,dodged:10,best:10,seconds:60,passed:true,practice:false,objective:true,preset:'level6-normal',...extra});
let p=cleanProfile({},'release-preview');
assert.equal(p.rank,0);p=applyResult(p,result());assert.equal(p.completed[0],1);assert.equal(p.rank,0);
assert.equal(applyResult(p,result()).records.length,1,'duplicate run ignored');
p=applyResult(p,result(1));p=applyResult(p,result(2));assert.equal(p.rank,1);assert.equal(p.completed[0],7);
assert.equal(cleanProfile(p,'release-preview').rank,1,'refresh retains earned rank');
assert.equal(applyResult(cleanProfile({},'release-preview'),result(0,{tier:10})).rank,0,'locked tier cannot promote');
for(const extra of [{objective:false},{seconds:59},{practice:true},{dodged:0},{hits:9}])assert.equal(applyResult(cleanProfile({},'release-preview'),result(0,extra)).completed[0],0);
let test=cleanProfile({rank:10,completed:Array(11).fill(7)},'testing');assert.equal(test.rank,0);test=applyResult(test,result(0,{profile:'testing'}));assert.equal(test.completed[0],0);
assert.throws(()=>importProfile(exportProfile(test),'release-preview'));
assert.throws(()=>importProfile('{broken','testing'));assert.equal(cleanProfile({avatar:'javascript:alert(1)'},'testing').avatar,'');
assert.equal(importProfile(exportProfile(p),'release-preview').rank,1);
assert.equal(cleanProfile({name:'  Example  ',settings:{edgeSpeed:Infinity}},'testing').name,'Example');
const route=result(2,{id:'full-route',preset:'level6-route-v1',completedLocations:3});
const earned=applyResult(cleanProfile({},'release-preview'),route);
assert.equal(earned.rank,1,'one complete route earns the next tier');
assert.equal(earned.completed[0],7);
for(const extra of [{completedLocations:0},{completedLocations:1},{completedLocations:2},{fatalHit:true},{passed:false},{seconds:59}]){
 assert.equal(applyResult(cleanProfile({},'release-preview'),{...route,...extra}).rank,0,'partial or fatal route cannot promote');
}
assert.equal(applyResult(cleanProfile({},'testing'),{...route,profile:'testing'}).rank,0);
assert.equal(importProfile(exportProfile(earned),'release-preview').records[0].completedLocations,3);
console.log('Progression: boundaries, isolated testing, promotion, duplicates, import and validation pass');
assert.equal(BUILD_MODE,'release');
const legacy=JSON.stringify({name:'Saved name',settings:{locked:false},completed:Array(11).fill(7),rank:10});
const storage={getItem:k=>k==='rift-reflex-v4-testing'?legacy:null};
const released=readProfile(storage,'release');assert.equal(released.name,'Saved name');assert.equal(released.settings.locked,false);assert.equal(released.rank,0,'testing unlocks cannot become earned ranks');
