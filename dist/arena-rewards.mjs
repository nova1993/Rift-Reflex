// Arena mastery is local training progress, independent of challenge ranks.
export const REWARDS=[
 {id:'first-blood',title:'First Blood',detail:'Defeat your first caster',field:'kills',goal:1},
 {id:'bridge-runner',title:'Bridge Runner',detail:'Survive 2 minutes in one run',field:'bestSeconds',goal:120},
 {id:'thread-the-needle',title:'Thread the Needle',detail:'Make 25 close dodges',field:'near',goal:25},
 {id:'spellbreaker',title:'Spellbreaker',detail:'Defeat 100 casters',field:'kills',goal:100},
 {id:'abyss-veteran',title:'Abyss Veteran',detail:'Reach 10,000 points in Hard',field:'hardBest',goal:10000},
];
const number=v=>Number.isFinite(v)?Math.max(0,Math.min(1e9,Math.floor(v))):0;
export function cleanMastery(value={}){const v=value&&typeof value==='object'?value:{};return {xp:number(v.xp),kills:number(v.kills),near:number(v.near),dodged:number(v.dodged),seconds:number(v.seconds),runs:number(v.runs),bestSeconds:number(v.bestSeconds),hardBest:number(v.hardBest),title:REWARDS.some(r=>r.id===v.title)?v.title:'',recent:Array.isArray(v.recent)?v.recent.filter(x=>typeof x==='string').map(x=>x.slice(0,80)).slice(0,40):[]};}
export const earnedRewards=m=>REWARDS.filter(r=>m[r.field]>=r.goal);
export function masteryLevel(xp){const level=Math.floor(Math.sqrt(number(xp)/100))+1,start=(level-1)**2*100,end=level**2*100;return {level,start,end,progress:(xp-start)/(end-start)};}
export const runXp=r=>Math.floor(Math.max(0,r.seconds||0)/5)+number(r.kills)*20+number(r.near)*8+number(r.dodged)*2;
export function awardRun(value,run,id){
 const m=cleanMastery(value);if(!id||m.recent.includes(id))return {mastery:m,xp:0,unlocked:[]};
 const previous=new Set(earnedRewards(m).map(r=>r.id)),xp=runXp(run);
 m.xp+=xp;m.kills+=number(run.kills);m.near+=number(run.near);m.dodged+=number(run.dodged);m.seconds+=number(run.seconds);m.runs++;m.bestSeconds=Math.max(m.bestSeconds,number(run.seconds));if(run.hard)m.hardBest=Math.max(m.hardBest,number(run.score));m.recent=[id,...m.recent].slice(0,40);
 const unlocked=earnedRewards(m).filter(r=>!previous.has(r.id));if(!m.title&&unlocked.length)m.title=unlocked[0].id;
 return {mastery:cleanMastery(m),xp,unlocked};
}
