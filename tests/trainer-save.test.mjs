import assert from "node:assert/strict";
import { cleanTrainingSave } from "../dist/trainer-save.mjs";
assert.equal(cleanTrainingSave(null).duration, 90);
const saved = cleanTrainingSave({
  champ: 99,
  pattern: -5,
  difficulty: Infinity,
  duration: 1,
  zoom: 100,
  records: [
    null,
    {
      champ: 0,
      score: 100,
      hits: 0,
      dodged: 1,
      best: 1,
      time: 60,
      pattern: 1,
      difficulty: 2,
      date: "2026-10-30",
    },
  ],
});
assert.equal(saved.champ, 10);
assert.equal(saved.pattern, 0);
assert.equal(saved.difficulty, 0);
assert.equal(saved.duration, 90);
assert.equal(saved.zoom, 30);
assert.equal(saved.records.length, 1);
assert.deepEqual(cleanTrainingSave(JSON.parse(JSON.stringify(saved))), saved);
assert.equal(
  cleanTrainingSave({ records: [{ champ: 99, score: 1, hits: 0, dodged: 1 }] })
    .records.length,
  0,
);
assert.equal(
  cleanTrainingSave({ records: [{ champ: 0, score: 1, hits: 200, dodged: 1 }] })
    .records[0].hits,
  5,
);
console.log("Trainer save validation and round-trip passed");

assert.equal(cleanTrainingSave({championLevel:999}).championLevel,18);
assert.equal(cleanTrainingSave({championLevel:-2}).championLevel,1);
assert.equal(cleanTrainingSave({difficulty:3}).difficulty,3);
assert.equal(cleanTrainingSave({arena:2}).arena,2);
assert.equal(cleanTrainingSave({records:[{champ:10,score:1,hits:0,dodged:1}]}).records.length,1);
