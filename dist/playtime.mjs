export const PLAYABLE_CHAMPIONS=['Jinx','Vi','Ekko','Caitlyn','Jayce','Viktor','Riven','Ahri','Nidalee','Sylas','Yasuo'];
const seconds=value=>Number.isFinite(value)?Math.max(0,Math.min(1e10,value)):0;

export function cleanPlaytime(value,records=[]){
 const champions={};
 if(value&&typeof value==='object'&&value.champions&&typeof value.champions==='object'){
  for(const name of PLAYABLE_CHAMPIONS)if(Object.hasOwn(value.champions,name))champions[name]=seconds(value.champions[name]);
 }else{
  // Older saves have no lifetime clock. Recover the time still present in their records.
  for(const record of records)if(PLAYABLE_CHAMPIONS.includes(record.champion))champions[record.champion]=(champions[record.champion]||0)+seconds(record.seconds);
 }
 return {champions};
}

export function playtimeTotal(playtime){return Object.values(playtime.champions).reduce((total,time)=>total+time,0);}
export function formatPlaytime(value){
 const s=Math.floor(seconds(value)),h=Math.floor(s/3600),m=Math.floor(s%3600/60);
 return h?`${h.toLocaleString()}h ${m}m`:m?`${m}m ${s%60}s`:`${s}s`;
}

export function createPlaytimeTracker(){
 let previous=0,champion='';
 return (playtime,state,name)=>{
  if(state.mode==='menu'||state.drill?.visualReview){previous=0;champion='';return 0;}
  if(!['play','paused','dead','win'].includes(state.mode)||!PLAYABLE_CHAMPIONS.includes(name)||!Number.isFinite(state.time))return 0;
  const time=Math.max(0,state.time);
  if(champion!==name||time<previous)previous=0;
  const delta=time-previous;previous=time;champion=name;
  // The simulation clock advances only in active play, including travel between encounters.
  if(delta>0)playtime.champions[name]=seconds((playtime.champions[name]||0)+delta);
  return delta;
 };
}
