const reserved = new Set(['KeyQ', 'KeyW', 'KeyE', 'KeyR', 'KeyS', 'KeyP']);
export const keyLabel = code => String(code).replace(/^(Key|Digit)/, '');
export const moveButton = settings => settings?.swapMouseButtons ? 0 : 2;
export const viewButton = settings => settings?.swapMouseButtons ? 2 : 0;
export const buttonHeld = (event, button) => !!(event.buttons & (button === 0 ? 1 : 2));
export const moveLabel = settings => settings?.swapMouseButtons ? 'Left-click' : 'Right-click';
const validKey = code => /^(Key[A-Z]|Digit[0-9])$/.test(code) && !reserved.has(code);

// Migrate the original D/F swap preference without altering earned progress.
export function cleanControls(settings = {}) {
  const lockKey = /^Key[A-Z]$/.test(settings.lockKey) && !reserved.has(settings.lockKey) ? settings.lockKey : 'KeyY';
  const followKey = /^(Space|Key[A-Z])$/.test(settings.followKey) && !reserved.has(settings.followKey) && settings.followKey !== lockKey ? settings.followKey : 'Space';
  const used = new Set([lockKey, followKey]);
  const choose = (requested, fallback) => {
    const key = [requested, fallback, 'KeyF', 'KeyD', 'KeyG', 'KeyH', 'Digit1'].find(k => validKey(k) && !used.has(k));
    used.add(key); return key;
  };
  const flashKey = choose(settings.flashKey, settings.swap ? 'KeyD' : 'KeyF');
  const ghostKey = choose(settings.ghostKey, settings.swap ? 'KeyF' : 'KeyD');
  return {swapMouseButtons: settings.swapMouseButtons === true, flashKey, ghostKey, lockKey, followKey, swap: flashKey === 'KeyD' && ghostKey === 'KeyF'};
}

export function bindControl(settings, action, code) {
  if (!['flashKey', 'ghostKey', 'lockKey', 'followKey'].includes(action)) return {error: 'Unknown control.'};
  if (!(validKey(code) || action === 'followKey' && code === 'Space')) return {error: 'Choose a letter or number. Q, W, E, R, S and P are reserved.'};
  if (action === 'lockKey' && !/^Key[A-Z]$/.test(code) || action === 'followKey' && code !== 'Space' && !/^Key[A-Z]$/.test(code)) return {error: 'Choose a letter for the camera shortcut.'};
  const next = {...settings};
  const conflict = ['flashKey', 'ghostKey', 'lockKey', 'followKey'].find(k => k !== action && next[k] === code);
  if (conflict) {
    if (['flashKey', 'ghostKey'].includes(action) && ['flashKey', 'ghostKey'].includes(conflict)) next[conflict] = next[action];
    else return {error: `${keyLabel(code)} is already used by ${({flashKey:'Flash',ghostKey:'Ghost',lockKey:'camera lock',followKey:'camera follow'})[conflict]}.`};
  }
  next[action] = code;
  return {settings: {...next, ...cleanControls(next)}};
}

export function spellSlot(code, settings) {
  if (code === settings.flashKey) return 5;
  if (code === settings.ghostKey) return 4;
  return ['KeyQ', 'KeyW', 'KeyE', 'KeyR'].indexOf(code);
}
