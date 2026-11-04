import assert from 'node:assert/strict';
import {objectiveHud} from '../dist/objective-hud.mjs';
const mid={arena:0,challengeStage:0,phase:0,outside:0,enraged:false,runMode:'release'};
assert(!objectiveHud(mid,'play').hidden);
assert(objectiveHud({...mid,phase:1},'play').hidden,'Hide on arrival in Mid');
const left=objectiveHud({...mid,phase:1,outside:0.1},'play');
assert(!left.hidden&&left.illustrated&&left.returning);
assert.equal(left.instruction,'Return to Mid Lane · progress paused');
assert(objectiveHud({...mid,phase:1,outside:0},'play').hidden,'Hide again after returning');
for(const challengeStage of [1,2]){
 const pit=objectiveHud({...mid,challengeStage},'play');assert(!pit.hidden&&pit.illustrated);
 const combat=objectiveHud({...mid,challengeStage,phase:1},'play');
 assert(!combat.hidden&&combat.illustrated,'Both pits retain the matching badge during combat');
 for(const tier of [0,1,7,10]){
  for(const remaining of [5,4,3,2,1,0]){
   const countdown=objectiveHud({...mid,challengeStage,tier,remaining},'play');
   assert(countdown.urgent,'Last five seconds must warn in every tier');
   assert.equal(countdown.clockText,'00:0'+remaining);
  }
  assert(!objectiveHud({...mid,challengeStage,tier,remaining:5.1},'play').urgent);
 }
}
assert.equal(objectiveHud({...mid,tier:0,remaining:0},'play').clockText,'');
assert(!objectiveHud({...mid,tier:0,remaining:0},'play').urgent,'Untimed Copper mid arrival should not warn');
assert.equal(objectiveHud({...mid,tier:1,remaining:90,outside:2.1},'play').clockText,'00:04');
for(const mode of ['menu','win','dead'])assert(objectiveHud({...mid,phase:1,outside:1},mode).hidden);
assert(objectiveHud({...mid,runMode:'practice'},'play').hidden);
assert.equal(objectiveHud({...mid,challengeStage:2,enraged:true},'play').instruction,'+1000% ENEMY PRESSURE');
for(const arena of [1,2])for(const challengeStage of [0,1,2]){
 const bridge=objectiveHud({...mid,arena,challengeStage},'play');
 assert.equal(bridge.key,'lane');assert.equal(bridge.title,'BRIDGE CHALLENGE');
 assert(!/Baron|dragon|Oracle/.test(bridge.instruction));
}
console.log('Objective HUD: Mid arrival, leaving, returning, completion and pit states pass');
