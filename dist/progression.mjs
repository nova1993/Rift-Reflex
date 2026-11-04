import {cleanControls} from './controls.mjs';
import {cleanPlaytime} from './playtime.mjs';
import {cleanStageAchievements} from './stage-achievements.mjs';
export const PATCH='16.21';
export const TIERS=['Copper','Iron','Bronze','Silver','Gold','Platinum','Emerald','Diamond','Master','Grandmaster','Challenger'];
export const TIMES=[60,65,70,80,90,100,110,120,150,165,180];
export const LIMITS=[7,6,6,5,5,4,4,3,2,1,0];
export const RATES=[65,70,75,80,84,87,90,93,96,98,100];
export const MIN_THREATS=[12,14,16,20,24,28,32,36,48,56,64];
export const BUILD_MODE='release'; // Player-facing progression; legacy testing saves remain isolated.
export const MODES=['testing','release','release-preview'];
const integer=(v,min,max,d=0)=>Number.isInteger(v)?Math.max(min,Math.min(max,v)):d;
export function cleanProfile(v={},mode=BUILD_MODE){
 if(!MODES.includes(mode))throw Error('Unknown save profile');
 v=v&&typeof v==='object'&&!Array.isArray(v)?v:{};
 const completed=Array.from({length:11},(_,i)=>integer(v.completed?.[i],0,7));
 let rank=0;while(rank<10&&completed[rank]===7)rank++;
 if(mode==='testing'){completed.fill(0);rank=0;}
 const records=Array.isArray(v.records)?v.records.filter(r=>r&&r.patch===PATCH&&typeof r.champion==='string'&&Number.isFinite(r.hits)&&Number.isFinite(r.dodged)&&r.profile===mode).slice(0,80).map(r=>({id:String(r.id||'').slice(0,60),patch:PATCH,profile:mode,champion:r.champion.slice(0,40),tier:integer(r.tier,0,10),stage:integer(r.stage,0,2),hits:integer(r.hits,0,1000),dodged:integer(r.dodged,0,10000),best:integer(r.best,0,10000),infinite:r.infinite===true,seconds:Math.max(0,Math.min(r.infinite===true?86400:360,Number(r.seconds)||0)),passed:r.passed===true,fatalHit:r.fatalHit===true,completedLocations:integer(r.completedLocations,0,3),practice:r.practice===true,date:String(r.date||'').slice(0,30),preset:String(r.preset||'').slice(0,80)})):[];
 const playtime=cleanPlaytime(v.playtime,records),stageAchievements=cleanStageAchievements(v.stageAchievements);
 const settings=v.settings&&typeof v.settings==='object'?v.settings:{};
 const bounded=(k,lo,hi,d)=>Number.isFinite(settings[k])?Math.max(lo,Math.min(hi,settings[k])):d;
 return {playtime,stageAchievements,achievements:{aramDodges:integer(v.achievements?.aramDodges,0,100000000),jukes:integer(v.achievements?.jukes,0,100000000)},schema:4,profile:mode,patch:PATCH,name:typeof v.name==='string'?v.name.trim().slice(0,24)||'Summoner':'Summoner',avatar:typeof v.avatar==='string'&&v.avatar.length<180000&&/^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]+$/.test(v.avatar)?v.avatar:'',rank,completed,mastered:mode!=='testing'&&rank===10&&completed[10]===7,records,settings:{locked:settings.locked!==false,edgeSpeed:bounded('edgeSpeed',5,45,20),cameraSensitivity:bounded('cameraSensitivity',0.5,2,1),steerMs:bounded('steerMs',35,150,75),cursorSize:bounded('cursorSize',0.75,1.75,1),hudScale:bounded('hudScale',0.75,1.3,1),master:bounded('master',0,1,0.75),effects:bounded('effects',0,1,0.7),voices:bounded('voices',0,1,0.8),music:bounded('music',0,1,0.3),...cleanControls(settings)}};
}
export function applyResult(profile,result){
 const p=cleanProfile(profile,profile.profile);
 if(!result||result.profile!==p.profile||result.patch!==PATCH||!Number.isInteger(result.tier)||result.tier<0||result.tier>=TIERS.length)return p;
 const r=cleanProfile({...p,records:[result,...p.records]},p.profile).records[0];
 if(!r||r.id!==result.id||p.records.some(x=>x.id===r.id))return p;
 if(result.milestones&&typeof result.milestones==='object'){
  p.achievements.aramDodges+=result.arena===1?integer(result.milestones.cleanDodges,0,10000):0;
  p.achievements.jukes+=result.arena===0?integer(result.milestones.jukeWindows,0,2000):0;
 }
 p.records.unshift(r);p.records=p.records.slice(0,80);
 if(p.profile!=='testing'&&!r.practice&&!r.infinite&&r.passed&&!r.fatalHit&&r.tier<=p.rank&&r.seconds>=TIMES[r.tier]&&r.hits<=LIMITS[r.tier]&&r.dodged+r.hits>=MIN_THREATS[r.tier]&&r.dodged*100>=RATES[r.tier]*(r.dodged+r.hits)&&result.objective===true&&(result.preset==='level6-normal'||result.preset==='level6-route-v1'&&r.completedLocations===3))p.completed[r.tier]|=result.preset==='level6-route-v1'?7:1<<r.stage;
 return cleanProfile(p,p.profile);
}
export function readProfile(storage,mode){try{
 const saved=storage.getItem('rift-reflex-v4-'+mode);if(saved)return cleanProfile(JSON.parse(saved),mode);
 if(mode==='release'){const old=cleanProfile(JSON.parse(storage.getItem('rift-reflex-v4-testing')||'{}'),'testing');return cleanProfile({name:old.name,avatar:old.avatar,settings:old.settings,playtime:old.playtime,achievements:old.achievements},mode);}
 return cleanProfile({},mode);
}catch{return cleanProfile({},mode);}}
// Only call with the authenticated response for this browser's player token.
// Restore tier access without inventing run records, achievements or playtime.
export function restoreServerRank(profile,server){
 const p=cleanProfile(profile,profile.profile);
 if(p.profile==='testing'||!server||typeof server.id!=='string'||!server.id||!Number.isInteger(server.rank)||server.rank<0||server.rank>=TIERS.length)return p;
 for(let i=0;i<server.rank;i++)p.completed[i]=7;
 return cleanProfile(p,p.profile);
}
export function exportProfile(p){return JSON.stringify({format:'RiftReflexSave',version:4,profile:p.profile,data:cleanProfile(p,p.profile)},null,2);}
export function importProfile(text,mode){
 if(typeof text!=='string'||text.length>2000000)throw Error('Save file is too large');
 const file=JSON.parse(text);
 if(file.format!=='RiftReflexSave'||file.version!==4||file.profile!==mode||file.data?.profile!==mode)throw Error('Choose a version 4 save from this same profile. Testing saves cannot become release achievements.');
 return cleanProfile(file.data,mode);
}
