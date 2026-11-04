// Accessing window.localStorage itself may throw (blocked storage/private policy).
// Delay access until the existing read/write recovery handlers are running.
export function storageAdapter(resolve=()=>globalThis.localStorage){
 return {
  getItem(key){return resolve().getItem(key);},
  removeItem(key){return resolve().removeItem(key);},
  setItem(key,value){
   const storage=resolve(),previous=storage.getItem(key);
   if(previous&&key.startsWith('rift-reflex-')&&/^[{[]/.test(value)){
    try{JSON.parse(previous);}catch{
     const recovery=key+'.unreadable-backup',backup=storage.getItem(recovery);
     if(backup&&backup!==previous)throw Error('An unreadable save needs recovery before it can be replaced.');
     if(!backup)storage.setItem(recovery,previous);
    }
   }
   storage.setItem(key,value);
  }
 };
}
export const browserStorage=storageAdapter();
