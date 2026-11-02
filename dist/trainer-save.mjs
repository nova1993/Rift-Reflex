export function cleanTrainingSave(value) {
  const clamp = (n, min, max, fallback) =>
    Number.isFinite(n) ? Math.max(min, Math.min(max, n)) : fallback;
  const integer = (n, min, max, fallback) =>
    Math.round(clamp(n, min, max, fallback));
  const v = value && typeof value === "object" ? value : {};
  return {
    champ: integer(v.champ, 0, 11, 10),
    championLevel: integer(v.championLevel, 1, 18, 6),
    arena: integer(v.arena, 0, 2, 0),
    progression: v.progression !== false,
    pattern: integer(v.pattern, 0, 2, 1),
    difficulty: integer(v.difficulty, 0, 3, 0),
    duration: [60, 90, 180].includes(v.duration) ? v.duration : 90,
    zoom: clamp(v.zoom, 18, 30, 23),
    quality: v.quality === 0 ? 0 : 1,
    sound: v.sound !== false,
    records: Array.isArray(v.records)
      ? v.records
          .filter(
            (r) =>
              r &&
              Number.isInteger(r.champ) &&
              r.champ >= 0 &&
              r.champ < 12 &&
              Number.isFinite(r.score) &&
              Number.isFinite(r.hits) &&
              Number.isFinite(r.dodged),
          )
          .slice(0, 40)
          .map((r) => ({
            champ: r.champ,
            pattern: integer(r.pattern, 0, 2, 1),
            difficulty: integer(r.difficulty, 0, 3, 0),
            score: integer(r.score, 0, 1000000, 0),
            hits: integer(r.hits, 0, 5, 0),
            dodged: integer(r.dodged, 0, 1000, 0),
            best: integer(r.best, 0, 1000, 0),
            time: clamp(r.time, 0, 180, 0),
            date:
              typeof r.date === "string" && /^\d{4}-\d{2}-\d{2}$/.test(r.date)
                ? r.date
                : "",
          }))
      : [],
  };
}
