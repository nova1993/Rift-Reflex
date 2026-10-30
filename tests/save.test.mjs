import assert from 'node:assert/strict';
import {validateSave,DEFAULTS} from '../dist/save.mjs';
assert.throws(()=>validateSave({version:2}));
assert.throws(()=>validateSave(null));
let a=validateSave({version:1,settings:{master:500,zoom:-2,hud:NaN,auto:'false'},selection:{champ:999,zone:-3,build:2},records:[{champ:0,zone:1,win:true,time:61,kills:42,level:7,date:'2026-10-30'},{champ:99}]});
assert.equal(a.settings.master,1);assert.equal(a.settings.zoom,7);assert.equal(a.settings.auto,false);assert.equal(a.settings.hud,DEFAULTS.hud);assert.deepEqual(a.selection,{champ:5,zone:0,build:2});assert.equal(a.records.length,1);
assert.deepEqual(validateSave(JSON.parse(JSON.stringify(a))),a);
console.log('Save schema validation, bounds and round-trip: passed');
