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
 assert(!objectiveHud({...mid,challengeStage,phase:1},'play').hidden,'Pit combat HUD remains unchanged');
}
for(const mode of ['menu','win','dead'])assert(objectiveHud({...mid,phase:1,outside:1},mode).hidden);
assert(objectiveHud({...mid,runMode:'practice'},'play').hidden);
assert.equal(objectiveHud({...mid,challengeStage:2,enraged:true},'play').instruction,'+1000% ENEMY PRESSURE');
for(const arena of [1,2])for(const challengeStage of [0,1,2]){
 const bridge=objectiveHud({...mid,arena,challengeStage},'play');
 assert.equal(bridge.key,'lane');assert.equal(bridge.title,'BRIDGE CHALLENGE');
 assert(!/Baron|dragon|Oracle/.test(bridge.instruction));
}
console.log('Objective HUD: Mid arrival, leaving, returning, completion and pit states pass');
