import assert from 'node:assert/strict';
import fs from 'node:fs';
import {resultRank,resultRankMarkup,nextTier,resultActionMarkup,canAdvanceTier} from '../dist/result-rank.mjs';
import {cleanProfile,applyResult,TIMES,PATCH} from '../dist/progression.mjs';
for(let tier=0;tier<=10;tier++){
 const r=resultRank({tier,runMode:'release'},true,tier);
 assert.equal(r.rank,Math.min(10,tier+1));assert.ok(fs.existsSync('dist/'+r.image));
 assert.match(resultRankMarkup({tier,runMode:'release'},true,tier),new RegExp(r.name+' rank'));
}
assert.equal(resultRank({tier:5,runMode:'practice'},true,2).rank,2);
assert.equal(resultRank({tier:4,runMode:'release'},false,0).image,'assets/copper-rank.webp');
assert.equal(resultRank({tier:0,runMode:'release'},true,1).rank,1,'post-promotion repaint cannot advance the reward twice');
console.log('Next-rank rewards: every tier, original assets, practice, failure and post-promotion repaint pass');
for(let tier=0;tier<10;tier++){
 const drill={tier,runMode:'release',passed:true,visualReview:false};
 assert.equal(nextTier(drill,true),tier+1);
 assert.match(resultActionMarkup(drill,true),/data-action="next-tier"/);
 assert.match(resultActionMarkup(drill,true),new RegExp(resultRank(drill,true,tier).name+' rank'));
 assert(canAdvanceTier({mode:'win',drill},tier+1));
 assert(!canAdvanceTier({mode:'win',drill},tier));
 assert(!canAdvanceTier({mode:'dead',drill},tier+1));
 assert(!canAdvanceTier({mode:'win',drill:{...drill,visualReview:true}},tier+1));
}
assert.equal(nextTier({tier:10,runMode:'release'},true),null);
assert.equal(nextTier({tier:0,runMode:'practice'},true),null);
assert.match(resultActionMarkup({tier:3,runMode:'release'},false),/TRY AGAIN/);
assert.match(resultActionMarkup({tier:3,runMode:'release'},true,true),/disabled/);
console.log('Next-tier controls: all promotions, retry, max tier, practice and preview guards pass');
let earned=cleanProfile({},'release');
for(let tier=0;tier<10;tier++){
 earned=applyResult(earned,{id:'next-tier-'+tier,profile:'release',patch:PATCH,champion:'Riven',tier,stage:2,hits:0,dodged:100,best:100,seconds:TIMES[tier],passed:true,practice:false,objective:true,preset:'level6-route-v1',completedLocations:3});
 assert.equal(earned.rank,tier+1);
 assert(canAdvanceTier({mode:'win',drill:{runMode:'release',tier,passed:true}},earned.rank),'A real full-route award must enable its next-tier action');
}
