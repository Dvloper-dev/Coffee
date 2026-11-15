export function clock(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) {
    return "0:00";
  }
  const total = Math.floor(ms / 1000);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
  }
  return `${minutes}:${String(seconds).padStart(2, "0")}`;
}

export function bassLabel(multiplier: number): string {
  if (multiplier >= 0.99 && multiplier <= 1.01) {
    return "flat";
  }
  return `${multiplier.toFixed(multiplier >= 10 ? 0 : 1)}x`;
}

export function speedLabel(rate: number): string {
  return `${rate.toFixed(2)}x`;
}

export function percent(value: number): string {
  return `${Math.round(value)}%`;
}
