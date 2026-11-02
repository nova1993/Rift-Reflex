export function objectiveHud(drill,mode){
 const key=drill.arena===0?['lane','baron','dragon'][drill.challengeStage]:'lane';
 const travel=drill.phase===0,mid=drill.arena===0&&drill.challengeStage===0;
 const returning=drill.outside>0;
 return {
  key,travel,returning,
  hidden:drill.runMode==='arena'||drill.runMode==='practice'||drill.runMode==='infinite'&&!returning||!['play','paused'].includes(mode)||(mid&&!travel&&!returning),
  illustrated:travel||returning,
  instruction:returning?(mid?'Return to Mid Lane':'Return to the training area')+' · progress paused':drill.enraged?'+1000% ENEMY PRESSURE':travel?'Reach the '+(key==='baron'?'Baron pit':key==='dragon'?'dragon pit':mid?'Mid Lane':'marked location'):'Dodge incoming skillshots',
  title:drill.arena===0?'MID LANE CHALLENGE':'BRIDGE CHALLENGE',
 };
}
