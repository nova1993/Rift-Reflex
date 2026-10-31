import {TIERS} from './progression.mjs';
export function resultRank(drill,won,earned){
 const advancing=won&&['release','release-preview','testing'].includes(drill.runMode);
 const rank=advancing?Math.min(10,Math.max(0,drill.tier)+1):earned;
 return {rank,name:TIERS[rank],label:advancing?(drill.tier>=10?'HIGHEST RANK':'NEXT RANK'):'EARNED RANK',image:rank?`assets/ui-original/ranks/${TIERS[rank].toLowerCase()}.png`:''};
}
const bounds={"bronze":[500,500,54,154,454,414],"challenger":[500,500,0,11,500,415],"diamond":[500,500,0,99,500,428],"emerald":[500,500,0,50,500,413],"gold":[500,500,37,48,461,434],"grandmaster":[500,500,0,47,500,473],"iron":[500,500,96,203,412,393],"master":[500,500,0,38,500,438],"platinum":[500,500,21,44,487,420],"silver":[500,500,29,114,475,416]};
export function nextTier(drill,won){return won&&drill.runMode==='release'&&Number.isInteger(drill.tier)&&drill.tier>=0&&drill.tier<10?drill.tier+1:null;}
export function canAdvanceTier(state,earned){const next=nextTier(state?.drill||{},state?.mode==='win');return next!==null&&state.drill.passed&&!state.drill.visualReview&&earned>=next;}
export function rankIconMarkup(rank,width=76,height=54){
 const name=TIERS[rank],b=bounds[name?.toLowerCase()];if(!b)return '';
 const scale=Math.min(width/(b[4]-b[2]),height/(b[5]-b[3]));
 return `<span class="rank-crop" style="width:${(b[4]-b[2])*scale}px;height:${(b[5]-b[3])*scale}px"><img src="assets/ui-original/ranks/${name.toLowerCase()}.png" alt="${name} rank" style="width:${b[0]*scale}px;height:${b[1]*scale}px;left:${-b[2]*scale}px;top:${-b[3]*scale}px"></span>`;
}
export function resultActionMarkup(drill,won,preview=false){
 const next=nextTier(drill,won);
 return next===null?'<button class="primary" data-action="retry">'+(won?'TRAIN AGAIN':'TRY AGAIN')+'</button>':`<button class="primary next-tier" data-action="next-tier" ${preview?'aria-disabled="true" title="Visual preview only; complete a real challenge to continue."':''} aria-label="Go to next tier: ${TIERS[next]}">${rankIconMarkup(next,48,36)}<span>NEXT TIER <small>${TIERS[next]}</small></span><span aria-hidden="true">»</span></button>`;
}
export function resultRankMarkup(drill,won,earned){
 const r=resultRank(drill,won,earned);
 const icon=rankIconMarkup(r.rank);
 return `<small>${r.label}</small><div id="resultRank">${icon}<strong>${r.name}</strong></div>`;
}
