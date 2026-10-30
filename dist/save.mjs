export const DEFAULTS = {
  movement: "wasd",
  auto: false,
  invertX: false,
  invertY: false,
  quality: 1,
  zoom: 15,
  sensitivity: 1,
  hud: 1,
  brightness: 1,
  numbers: true,
  bars: true,
  master: 0.55,
  sfx: 0.65,
  music: 0,
};
export function validateSave(v) {
  if (!v || v.version !== 1 || typeof v !== "object")
    throw new Error("This is not an Arcane Survivors save.");
  const settings = { ...DEFAULTS };
  const p = v.settings || {};
  for (const k of ["auto", "numbers", "bars", "invertX", "invertY"])
    if (typeof p[k] === "boolean") settings[k] = p[k];
  for (const [k, min, max] of [
    ["quality", 0, 1],
    ["zoom", 7, 30],
    ["sensitivity", 0.2, 3],
    ["hud", 0.7, 1.3],
    ["brightness", 0.6, 1.5],
    ["master", 0, 1],
    ["sfx", 0, 1],
    ["music", 0, 1],
  ])
    if (typeof p[k] === "number" && Number.isFinite(p[k]))
      settings[k] = Math.max(min, Math.min(max, p[k]));
  if (["wasd", "league"].includes(p.movement)) settings.movement = p.movement;
  const records = Array.isArray(v.records)
    ? v.records
        .slice(0, 50)
        .filter(
          (r) =>
            r &&
            Number.isInteger(r.champ) &&
            r.champ >= 0 &&
            r.champ < 6 &&
            Number.isInteger(r.zone) &&
            r.zone >= 0 &&
            r.zone < 5 &&
            typeof r.win === "boolean" &&
            Number.isFinite(r.time) &&
            r.time >= 0 &&
            r.time < 7200 &&
            Number.isInteger(r.kills) &&
            r.kills >= 0 &&
            r.kills < 100000 &&
            Number.isInteger(r.level) &&
            r.level >= 1 &&
            r.level <= 100,
        )
        .map((r) => ({
          champ: r.champ,
          zone: r.zone,
          win: r.win,
          time: r.time,
          kills: r.kills,
          level: r.level,
          date:
            typeof r.date === "string" && /^\d{4}-\d{2}-\d{2}$/.test(r.date)
              ? r.date
              : "",
        }))
    : [];
  return {
    version: 1,
    settings,
    records,
    selection: {
      champ: Math.max(
        0,
        Math.min(
          5,
          Number.isInteger(v.selection?.champ) ? v.selection.champ : 0,
        ),
      ),
      zone: Math.max(
        0,
        Math.min(4, Number.isInteger(v.selection?.zone) ? v.selection.zone : 1),
      ),
      build: Math.max(
        0,
        Math.min(
          3,
          Number.isInteger(v.selection?.build) ? v.selection.build : 1,
        ),
      ),
    },
  };
}
