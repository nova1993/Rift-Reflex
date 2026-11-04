import test from 'node:test';
import assert from 'node:assert/strict';
import {LANGUAGES,MESSAGES} from '../dist/menu-locales.mjs';
import {resolveLanguage,translateText} from '../dist/menu-i18n.mjs';
test('All language options map to complete core-copy packs with matching placeholders',()=>{
 assert.equal(LANGUAGES.length,28);
 assert.equal(new Set(LANGUAGES.map(l=>l.id)).size,28);
 for(const l of LANGUAGES){
  assert.ok(/^[a-zA-Z ()]+$/.test(l.name),'Picker names must stay English');
  assert.deepEqual(Object.keys(MESSAGES[l.pack]).sort(),Object.keys(MESSAGES.en).sort());
  for(const [key,value] of Object.entries(MESSAGES[l.pack])){
   assert.ok(value.trim());
   assert.deepEqual((value.match(/\{\d+\}/g)||[]).sort(),(key.match(/\{\d+\}/g)||[]).sort(),l.id+' '+key);
  }
 }
});
test('Rank requirements localize dynamically without changing numeric rules',()=>{
 assert.equal(translateText('Complete Silver to unlock Gold.','fr_FR'),'Terminez Argent pour débloquer Or.');
 assert.equal(translateText('Complete Challenger to master every tier.','ja_JP'),'チャレンジャーをクリアして全ランク制覇。');
 assert.equal(translateText('23 / 29 dodged','fr_FR'),'23 / 29 esquivés');
 assert.equal(translateText('TRAINING LEVEL 18','fr_FR'),'NIVEAU D’ENTRAÎNEMENT 18');
 assert.equal(translateText('220 XP to level 2 · Rank is earned by completing tiers.','ja_JP'),'レベル2まで220 XP · ランクはチャレンジのクリアで上がります。');
});
test('Fallback and whitespace preserve original game names, bindings and unknown copy',()=>{
 for(const source of ['Yasuo','Flash','Ghost','Q W E R','F','Wannabe','An unknown future label']){
  for(const l of LANGUAGES)assert.equal(translateText(source,l.id),source);
 }
 assert.equal(translateText('  START TRAINING  ','fr_FR'),'  COMMENCER  ');
 assert.equal(translateText('  START TRAINING  ','en_GB'),'  START TRAINING  ');
 assert.equal(resolveLanguage('invalid').id,'en_US');
 assert.equal(resolveLanguage('ar_AE').dir,'rtl');
});
