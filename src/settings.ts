import type { StorageSettings } from "./models";

export const MIN_RETENTION_HOURS = 1;
export const MAX_RETENTION_HOURS = 24 * 30;

export function validateStorageSettings(settings: StorageSettings): string | null {
  if (!Number.isInteger(settings.retentionHours)
    || settings.retentionHours < MIN_RETENTION_HOURS
    || settings.retentionHours > MAX_RETENTION_HOURS) {
    return "A retenção deve ficar entre 1 hora e 30 dias.";
  }
  if (settings.captureDirectory.trim().length === 0
    || settings.permanentDirectory.trim().length === 0) {
    return "Informe os dois diretórios de armazenamento.";
  }
  return null;
}

export function futureSettingsNotice(settings: StorageSettings): string {
  const unit = settings.retentionHours === 1 ? "hora" : "horas";
  return `Novas capturas usarão ${settings.retentionHours} ${unit}; itens existentes não serão movidos nem reprogramados.`;
}
