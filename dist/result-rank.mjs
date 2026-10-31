import {TIERS} from './progression.mjs';
export function resultRank(drill,won,earned){
 const advancing=won&&drill.runMode!=='practice';
 const rank=advancing?Math.min(10,Math.max(0,drill.tier)+1):earned;
 return {rank,name:TIERS[rank],label:advancing?(drill.tier>=10?'HIGHEST RANK':'NEXT RANK'):'EARNED RANK',image:rank?`assets/ui-original/ranks/${TIERS[rank].toLowerCase()}.png`:''};
}
const bounds={"bronze":[500,500,54,154,454,414],"challenger":[500,500,0,11,500,415],"diamond":[500,500,0,99,500,428],"emerald":[500,500,0,50,500,413],"gold":[500,500,37,48,461,434],"grandmaster":[500,500,0,47,500,473],"iron":[500,500,96,203,412,393],"master":[500,500,0,38,500,438],"platinum":[500,500,21,44,487,420],"silver":[500,500,29,114,475,416]};
export function resultRankMarkup(drill,won,earned){
 const r=resultRank(drill,won,earned);
 const b=bounds[r.name.toLowerCase()];let icon='';if(b&&r.image){const scale=Math.min(76/(b[4]-b[2]),54/(b[5]-b[3]));icon=`<span class="rank-crop" style="width:${(b[4]-b[2])*scale}px;height:${(b[5]-b[3])*scale}px"><img src="${r.image}" alt="${r.name} rank" style="width:${b[0]*scale}px;height:${b[1]*scale}px;left:${-b[2]*scale}px;top:${-b[3]*scale}px"></span>`;}
 return `<small>${r.label}</small><div id="resultRank">${icon}<strong>${r.name}</strong></div>`;
}
