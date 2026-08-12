// Formatação de atalhos para exibição. A fonte é sempre HotkeySettings vindo
// do processo nativo: nenhuma superfície deve fixar a tecla no markup, senão a
// dica mente quando o usuário reconfigura o atalho.

/** "CommandOrControl+Shift+4" → "Ctrl Shift 4", no estilo visual das dicas. */
export function formatHotkey(accelerator: string): string {
  return accelerator
    .split("+")
    .map((part) => part.trim())
    .filter((part) => part.length > 0)
    .map((part) => (part === "CommandOrControl" || part === "CmdOrCtrl" ? "Ctrl" : part))
    .join(" ");
}
