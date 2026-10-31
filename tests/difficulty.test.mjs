import assert from 'node:assert/strict';
import fs from 'node:fs';
import {TIERS,TIMES,LIMITS,RATES,MIN_THREATS,cleanProfile,applyResult,PATCH} from '../dist/progression.mjs';
const rust=fs.readFileSync('src/challenge_rules.rs','utf8');
for(const [key,values]of [['TIMES',TIMES],['HITS',LIMITS],['RATES',RATES]]){
 const array=rust.match(new RegExp(String.raw`pub const ${key}:[^=]+ = \[(.*?)\];`))?.[1];
 assert.deepEqual(array.split(',').map(Number),values,'Menu and save validation must agree with simulation '+key);
}
let profile=cleanProfile({},'release');
for(let tier=0;tier<TIERS.length;tier++){
 if(tier){assert(TIMES[tier]>TIMES[tier-1]);assert(LIMITS[tier]<=LIMITS[tier-1]);assert(RATES[tier]>RATES[tier-1]);assert(MIN_THREATS[tier]>MIN_THREATS[tier-1]);}
 const result={id:'new-balance-'+tier,profile:'release',patch:PATCH,champion:'Jinx',tier,stage:2,hits:0,dodged:100,best:100,seconds:TIMES[tier],passed:true,objective:true,preset:'level6-route-v1',completedLocations:3};
 for(const bad of [{seconds:TIMES[tier]-1},{hits:LIMITS[tier]+1},{dodged:MIN_THREATS[tier]-1}])assert.equal(applyResult(profile,{...result,...bad}).completed[tier],0);
 profile=applyResult(profile,result);assert.equal(profile.completed[tier],7);
}
assert.equal(profile.mastered,true);
assert.deepEqual(LIMITS.slice(8),[2,1,0]);assert.deepEqual(RATES.slice(8),[96,98,100]);
const legacy=cleanProfile({name:'Existing player',completed:[7,7,7]},'release');assert.equal(legacy.rank,3);
console.log('Difficulty: simulation/menu/save parity, every tier harder, apex boundaries, complete ladder and legacy Silver preserved.');
