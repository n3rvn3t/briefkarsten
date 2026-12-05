/** Dateigröße auf Deutsch: „812 KB“, „4,3 MB“, „1,2 GB“. */
export function formatBytes(n: number): string {
  if (n < 1024 * 1024) return `${Math.max(n > 0 ? 1 : 0, Math.round(n / 1024))} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;
  return `${(n / 1024 / 1024 / 1024).toFixed(1).replace(".", ",")} GB`;
}
