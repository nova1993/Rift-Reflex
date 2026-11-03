import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createRecordsClient,runSettings,runResult} from '../dist/global-records.mjs';
import {createXpLedger,xpLevel} from '../dist/training-xp.mjs';
import {TIERS,TIMES,LIMITS,RATES,MIN_THREATS,cleanProfile,applyResult} from '../dist/progression.mjs';
import {tierAvailable} from '../dist/lobby-ranks.mjs';
const memory=new Map(),storage={getItem:k=>memory.get(k),setItem:(k,v)=>memory.set(k,v)};
let ledger=createXpLedger(storage);assert.equal(ledger.update(30),30);assert.equal(ledger.update(30),0);assert.equal(ledger.update(60),30);assert.equal(ledger.total,60);ledger=createXpLedger(storage);assert.equal(ledger.total,60);ledger.reset();ledger.update(10);assert.equal(ledger.total,70);assert.equal(ledger.update(NaN),0);
for(let level=1;level<=500;level++){const boundary=250*(level-1)*level/2;assert.equal(xpLevel(boundary).level,level);if(level>1)assert.equal(xpLevel(boundary-1).level,level-1);assert.equal(xpLevel(boundary).progress,0);}
const calls=[];const client=createRecordsClient({storage,configLoader:async()=>({url:'https://huzwplkwhndimwoejbll.supabase.co',key:'test-public-key'}),fetcher:async(url,options)=>{const body=JSON.parse(options.body);calls.push(body);return {ok:true,json:async()=>body.action==='start'?{ticket:'ticket',id:'player'}:body.action==='board'?{rows:[],achievements:{}}:{saved:true,rank:4,xp:3000}};}});
await client.start({mode:'challenges',tier:3,champion:'Riven',hp:3,hard:false},'First name');await client.finish({xp:30},'First name');await client.rename('New name');
assert.match(calls[0].token,/^[a-f0-9]{64}$/);assert.equal(calls[0].token,calls[2].token,'Rename keeps stable player identity');assert.deepEqual(Object.keys(calls[2].payload),['name'],'Name update cannot send rank or XP');assert.equal(await client.finish({xp:30},'New name'),false,'Only one finish per launch');
await client.board();await client.board();assert.equal(calls.filter(c=>c.action==='board').length,1,'Boards cache for one minute');assert.equal(calls.at(-1).token,'','Public reads send no player identity');
assert.equal(runSettings({drill:{visualReview:true,runMode:'release'}},['Riven']),null);
assert.equal(runSettings({champ:0,drill:{runMode:'arena',tier:5,combat:{hard:true,maxHp:1}}},['Riven']).hp,1);
let p=cleanProfile({},'release');for(let i=0;i<TIERS.length;i++){
 assert(tierAvailable(p,i));if(i<10)assert(!tierAvailable(p,i+1),'Future tiers stay locked');
 const bad={id:'bad'+i,profile:'release',patch:'16.21',champion:'Riven',tier:i,stage:2,hits:LIMITS[i]+1,dodged:100,seconds:TIMES[i],passed:true,completedLocations:3,objective:true,preset:'level6-route-v1',best:30};
 assert.equal(applyResult(p,bad).rank,p.rank,'Hit-limit failure never promotes');
 p=applyResult(p,{...bad,id:'pass'+i,hits:0});assert.equal(p.rank,Math.min(i+1,10));
 p=cleanProfile(JSON.parse(JSON.stringify({...p,name:'Changed '+i})),'release');assert.equal(p.rank,Math.min(i+1,10),'Reload and rename preserve earned rank');assert.equal(p.completed[i],7);
}
assert(p.mastered);assert.equal(TIMES.length,TIERS.length);assert.equal(RATES.length,TIERS.length);assert.equal(MIN_THREATS.length,TIERS.length);
const sql=readFileSync(new URL('../supabase/migrations/20261103142718_preserve_existing_rank.sql',import.meta.url),'utf8');
for(const [name,values] of [['times',TIMES],['limits',LIMITS],['rates',RATES],['threats',MIN_THREATS]]){
 const stored=sql.match(new RegExp(name+' integer\\[\\]:=array\\[([^\\]]+)\\]'));
 assert(stored,`Server configuration exists: ${name}`);assert.deepEqual(stored[1].split(',').map(Number),values,`Server and game agree on every tier: ${name}`);
}
console.log('PASS: all ranks, locked tiers, final tier, reload/rename, 500 XP levels, idempotent XP, private tokens, board cache and single run submission');
