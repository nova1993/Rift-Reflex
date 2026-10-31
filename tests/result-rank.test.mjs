import assert from 'node:assert/strict';
import fs from 'node:fs';
import {resultRank,resultRankMarkup} from '../dist/result-rank.mjs';
for(let tier=0;tier<=10;tier++){
 const r=resultRank({tier,runMode:'release'},true,tier);
 assert.equal(r.rank,Math.min(10,tier+1));assert.ok(fs.existsSync('dist/'+r.image));
 assert.match(resultRankMarkup({tier,runMode:'release'},true,tier),new RegExp(r.name+' rank'));
}
assert.equal(resultRank({tier:5,runMode:'practice'},true,2).rank,2);
assert.equal(resultRank({tier:4,runMode:'release'},false,0).image,'');
assert.equal(resultRank({tier:0,runMode:'release'},true,1).rank,1,'post-promotion repaint cannot advance the reward twice');
console.log('Next-rank rewards: every tier, original assets, practice, failure and post-promotion repaint pass');
