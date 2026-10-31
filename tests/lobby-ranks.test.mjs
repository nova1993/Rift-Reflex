import assert from 'node:assert/strict';
import fs from 'node:fs';
import {cleanProfile,applyResult,readProfile,exportProfile,importProfile,TIERS,TIMES,LIMITS,RATES,PATCH} from '../dist/progression.mjs';
import {tierAvailable,tierCompleted,tierRequirement,progressionMessage,rankWindow,rankImage} from '../dist/lobby-ranks.mjs';
import {PROFILE_CRESTS} from '../dist/profile-crest-assets.mjs';
const result=(tier,extra={})=>({id:`rank-test-${tier}`,profile:'release',patch:PATCH,champion:'Jinx',tier,stage:2,hits:0,dodged:40,best:40,seconds:TIMES[tier],passed:true,practice:false,objective:true,preset:'level6-route-v1',completedLocations:3,...extra});
let p=cleanProfile({},'release');
assert.equal(TIERS[0],'Copper');
assert.equal(rankImage(0),'assets/copper-rank.webp');
for(let i=0;i<TIERS.length;i++)assert(fs.existsSync('dist/'+rankImage(i)));
assert.equal(tierRequirement(1),'Complete Copper to unlock Iron.');
for(let tier=0;tier<TIERS.length;tier++){
 assert.equal(p.rank,tier);
 for(let i=0;i<TIERS.length;i++){assert.equal(tierAvailable(p,i),i<=tier);assert.equal(tierCompleted(p,i),i<tier);}
 assert(!tierAvailable(p,-1));assert(!tierAvailable(p,11));assert(!tierAvailable(p,NaN));assert(!tierAvailable(p,1.5));
 assert.equal(progressionMessage(p,tier),tier===10?'Complete Challenger to master every tier.':`Complete ${TIERS[tier]} to unlock ${TIERS[tier+1]}.`);
 for(const extra of [{passed:false},{seconds:TIMES[tier]-1},{hits:LIMITS[tier]+1},{dodged:0},{objective:false},{completedLocations:2},{practice:true},{infinite:true}])assert.equal(applyResult(p,result(tier,extra)).completed[tier],0);
 if(tier<10){assert.equal(applyResult(p,result(tier+1)).rank,tier);assert.match(tierRequirement(tier+1),new RegExp(TIERS[tier]));}
 const oldRank=p.rank;for(let i=0;i<11;i++){progressionMessage(p,i);rankWindow(i);}assert.equal(p.rank,oldRank,'Browsing cannot mutate earned rank');
 p=applyResult(p,result(tier));assert(tierCompleted(p,tier));
 const encoded=JSON.stringify(p),storage={getItem:key=>key==='rift-reflex-v4-release'?encoded:null};
 assert.deepEqual(readProfile(storage,'release'),p,'Reload through the existing save loader preserves progression');
 assert.deepEqual(importProfile(exportProfile(p),'release'),p);
 assert.equal(TIMES[tier]>0&&LIMITS[tier]>=0&&RATES[tier]<=100,true);
}
assert.equal(p.mastered,true);assert.match(progressionMessage(p,10),/All tiers complete/);
const legacy=cleanProfile({name:'Existing player',completed:[7,7,7],settings:{swap:true},records:[]},'release');
assert.equal(legacy.rank,3);assert.equal(legacy.name,'Existing player');assert.equal(legacy.settings.swap,true);
assert.deepEqual(rankWindow(3),[1,6]);assert.deepEqual(rankWindow(0),[0,5]);assert.deepEqual(rankWindow(10),[6,11]);
assert.equal(Object.keys(PROFILE_CRESTS).length,10);
for(const art of Object.values(PROFILE_CRESTS)){assert(fs.existsSync('dist/'+art.file));assert(art.diameter>0&&art.diameter<1);assert(art.center.every(n=>n>0&&n<1));}
console.log('Rank lobby: all 11 tiers, locked launches, failed/partial runs, completion, reload/import preservation, browsing, final tier and original crest assets pass.');