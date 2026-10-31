import {TIERS} from './progression.mjs';
export function tierAvailable(profile,tier){return Number.isInteger(tier)&&tier>=0&&tier<TIERS.length&&tier<=profile.rank;}
export function tierCompleted(profile,tier){return tierAvailable(profile,tier)&&profile.completed[tier]===7;}
export function tierRequirement(tier){return tier>0&&tier<TIERS.length?`Complete ${TIERS[tier-1]} to unlock ${TIERS[tier]}.`:'Begin your first challenge.';}
export function progressionMessage(profile,tier){
 if(!tierAvailable(profile,tier))return tierRequirement(tier);
 if(tierCompleted(profile,tier))return tier===TIERS.length-1?'All tiers complete. Replay your final challenge.':`Completed. Replay ${TIERS[tier]} or continue with ${TIERS[profile.rank]}.`;
 return tier===TIERS.length-1?'Complete Challenger to master every tier.':`Complete ${TIERS[tier]} to unlock ${TIERS[tier+1]}.`;
}
export function rankWindow(selected){const start=Math.max(0,Math.min(TIERS.length-5,selected-2));return [start,start+5];}

// Copper is the trainer's custom starter badge; Iron and above use League originals.
export function rankImage(tier){return tier===0?'assets/copper-rank.webp':TIERS[tier]?`assets/ui-original/ranks/${TIERS[tier].toLowerCase()}.png`:'';}
