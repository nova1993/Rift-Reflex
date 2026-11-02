// Trainer-specific dodge assistance, not an official League champion rating.
// Order is presentation only: saved/engine champion IDs remain unchanged.
const rows=[
 ['Yasuo',1,'Easy','Wind Wall blocks missiles; E chains through fresh enemy targets.'],
 ['Riven',2,'Accessible','Three Q dashes plus E give frequent escape options.'],
 ['Nidalee',2,'Accessible','Cougar W gives a repeatable, short-cooldown leap.'],
 ['Ekko',2,'Accessible','E provides a roll; R rewinds to your earlier position.'],
 ['Ahri',3,'Moderate','Three R dashes, then a long cooldown. Save each charge.'],
 ['Ezreal',3,'Moderate','Arcane Shift blinks to the cursor. Arena Q hits shorten its cooldown.'],
 ['Sylas',3,'Moderate','E can dodge freely; extra movement needs an enemy target.'],
 ['Caitlyn',4,'Demanding','E moves backward. Aim opposite your escape direction.'],
 ['Vi',4,'Demanding','Q needs charge timing and slows you while charging.'],
 ['Jayce',5,'Hard','No champion dodge spell here. Use footwork, Flash and Ghost.'],
 ['Viktor',5,'Hard','No champion dodge spell here. Use footwork, Flash and Ghost.'],
 ['Jinx',5,'Hard','Footwork, Flash and Ghost only, with lower movement speed.'],
];
const ratings=new Map(rows.map(([name,stars,label,reason],order)=>[name,{stars,label,reason,order}]));
export const championDifficulty=name=>ratings.get(name);
export const difficultyOrder=names=>names.map((_,i)=>i).sort((a,b)=>(ratings.get(names[a])?.order??999)-(ratings.get(names[b])?.order??999));
export function difficultyStars(name){
 const r=ratings.get(name);if(!r)return '';
 return `<span class="difficulty-stars" role="img" aria-label="Dodge difficulty: ${r.stars} of 5 stars, ${r.label}">${Array.from({length:5},(_,i)=>`<svg viewBox="0 0 20 20" class="${i<r.stars?'filled':'empty'}" aria-hidden="true"><path d="m10 1.7 2.5 5.2 5.8.8-4.2 4.1 1 5.7-5.1-2.7-5.1 2.7 1-5.7-4.2-4.1 5.8-.8Z"/></svg>`).join('')}</span>`;
}
