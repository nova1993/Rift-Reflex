export function objectiveHud(drill,mode){
 const key=drill.arena===0?['lane','baron','dragon'][drill.challengeStage]:'lane';
 const travel=drill.phase===0,mid=drill.arena===0&&drill.challengeStage===0;
 const returning=drill.outside>0;
 const clock=Math.ceil(Math.max(0,returning?6-drill.outside:drill.remaining||0));
 const untimed=!returning&&travel&&mid&&drill.tier===0;
 return {
  key,travel,returning,clock,
  clockText:untimed?'':String(Math.floor(clock/60)).padStart(2,'0')+':'+String(clock%60).padStart(2,'0'),
  urgent:!untimed&&(clock<=5||returning||!!drill.enraged),
  hidden:drill.runMode==='arena'||drill.runMode==='practice'||drill.runMode==='infinite'&&!returning||!['play','paused'].includes(mode)||(mid&&!travel&&!returning),
  illustrated:key==='baron'||key==='dragon'||travel||returning,
  instruction:returning?(mid?'Return to Mid Lane':'Return to the training area')+' · progress paused':drill.enraged?'+1000% ENEMY PRESSURE':travel?'Reach the '+(key==='baron'?'Baron pit':key==='dragon'?'dragon pit':mid?'Mid Lane':'marked location'):'Dodge incoming skillshots',
  title:drill.arena===0?'MID LANE CHALLENGE':'BRIDGE CHALLENGE',
 };
}
