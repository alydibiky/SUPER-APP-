// Exact things are decided by code: how many GB to show. 1 GB = 1024 MB, one decimal, ".0" dropped.
export function gb(mb: number): string {
  if (!Number.isFinite(mb) || mb <= 0) return "0";
  const tenths = Math.round((mb / 1024) * 10);
  const whole = Math.floor(tenths / 10);
  const rest = tenths % 10;
  return rest === 0 ? String(whole) : `${whole}.${rest}`;
}

/** Share of the bar to fill, 0–100, never outside that range. */
export function percent(used: number, budget: number): number {
  if (!Number.isFinite(used) || !Number.isFinite(budget) || budget <= 0 || used <= 0) return 0;
  return Math.min(100, (used / budget) * 100);
}
