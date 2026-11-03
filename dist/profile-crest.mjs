import {PROFILE_CRESTS} from './profile-crest-assets.mjs';
import {TIERS} from './progression.mjs';

// Visible bounds of the existing packed originals (alpha >= 12), plus a
// four-pixel gutter. Some source canvases contain large transparent tails.
const FRAMES={
 iron:[369,384,0,0,368,255],bronze:[384,266,8,0,377,232],
 silver:[384,269,16,10,368,227],gold:[384,293,4,14,378,292],
 platinum:[384,248,22,12,366,243],emerald:[384,333,4,8,380,272],
 diamond:[384,305,5,17,379,299],master:[384,348,5,2,379,339],
 grandmaster:[384,349,20,9,363,338],challenger:[305,384,2,49,303,379],
};
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
export function profileCrestMarkup(tier,avatar,id='account-portrait'){
 const rank=TIERS[tier]||TIERS[0],key=rank.toLowerCase(),art=PROFILE_CRESTS[key],clip=esc(id);
 if(!art)return `<svg class="profile-crest-art" viewBox="0 0 90 76" aria-hidden="true"><defs><clipPath id="${clip}"><circle cx="31" cy="31" r="24"/></clipPath></defs><circle cx="31" cy="31" r="25" fill="#061723" stroke="#ba9b62" stroke-width="1.5"/><image href="${esc(avatar)}" x="7" y="7" width="48" height="48" preserveAspectRatio="xMidYMid slice" clip-path="url(#${clip})"/><svg x="36" y="33" width="54" height="40" viewBox="140 70 490 350"><image href="assets/copper-rank.webp" width="768" height="512"/></svg></svg>`;
 const [w,h,l,t,r,b]=FRAMES[key],cx=art.center[0]*w,cy=art.center[1]*h,d=art.diameter*w;
 return `<svg class="profile-crest-art" viewBox="${l-4} ${t-4} ${r-l+8} ${b-t+8}" aria-hidden="true"><defs><clipPath id="${clip}"><circle cx="${cx}" cy="${cy}" r="${d/2}"/></clipPath></defs><circle cx="${cx}" cy="${cy}" r="${d/2}" fill="#061723"/><image href="${esc(avatar)}" x="${cx-d/2}" y="${cy-d/2}" width="${d}" height="${d}" preserveAspectRatio="xMidYMid slice" clip-path="url(#${clip})"/><image href="${art.file}" width="${w}" height="${h}"/></svg>`;
}
