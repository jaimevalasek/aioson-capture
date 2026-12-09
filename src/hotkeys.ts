// Formatação de atalhos para exibição. A fonte é sempre HotkeySettings vindo
// do processo nativo: nenhuma superfície deve fixar a tecla no markup, senão a
// dica mente quando o usuário reconfigura o atalho.

import type { HotkeySettings } from "./models";

/** "CommandOrControl+Shift+4" → "Ctrl Shift 4", no estilo visual das dicas. */
export function formatHotkey(accelerator: string): string {
  return accelerator
    .split("+")
    .map((part) => part.trim())
    .filter((part) => part.length > 0)
    .map((part) => (part === "CommandOrControl" || part === "CmdOrCtrl" ? "Ctrl" : part))
    .join(" ");
}

/**
 * Nome visível da ação do atalho `launcher`: ele abre a seleção e o modo é
 * escolhido na barra da região marcada (CAP-select-then-choose-hotkeys). A
 * chave salva continua `launcher`, para o valor personalizado continuar valendo.
 */
export const CHOOSE_FLOW_LABEL = "Selecionar e escolher";

/** Rótulo de cada campo da tela de atalhos, na ordem em que aparecem. */
export const HOTKEY_FIELD_LABELS: Readonly<Record<keyof HotkeySettings, string>> = {
  launcher: CHOOSE_FLOW_LABEL,
  screenshot: "Screenshot",
  recording: "Gravação",
  video: "Vídeo",
};

/**
 * Dica do estado vazio do editor. Com as configurações carregadas, mostra as
 * teclas configuradas; antes disso, não cita tecla nenhuma.
 */
export function captureEntryHint(settings: HotkeySettings | null): string {
  if (settings === null) {
    return `Use o atalho de captura ou o de ${CHOOSE_FLOW_LABEL} para marcar uma região.`;
  }
  return `Use ${formatHotkey(settings.screenshot)} para capturar uma região ou ${formatHotkey(settings.launcher)} (${CHOOSE_FLOW_LABEL}) para decidir o que fazer com ela.`;
}
