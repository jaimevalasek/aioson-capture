import { CHOOSE_FLOW_LABEL, formatHotkey } from "./hotkeys";
import type {
  CaptureMode,
  CaptureSelectionContext,
  HotkeySettings,
  PhysicalRect,
  RegionSelection,
} from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";
import { type AdjustPhase, regionMeetsMinimum } from "./region-adjust";

/**
 * Barra do atalho "Selecionar e escolher" (CAP-select-then-choose-chooser):
 * a região marcada oferece Copiar, Salvar, 30 s e Vídeo. Copiar e Salvar são os
 * do print; 30 s e Vídeo armam a região ajustada sem começar a gravar.
 */

/**
 * Nome visível da ação do atalho `launcher`. Mora em `hotkeys.ts`, que também
 * monta os rótulos da tela de atalhos; aqui só é reexportado.
 */
export { CHOOSE_FLOW_LABEL };

export type ChoiceMode = Exclude<CaptureMode, "screenshot">;

/**
 * A barra da região marcada oferece 30 s e Vídeo só na seleção aberta pelo
 * atalho do fluxo. O contexto reemitido ao trocar de display traz o mesmo
 * campo, então a escolha continua no outro monitor (AC-select-then-choose-01).
 */
export function offersChoice(
  context: Pick<CaptureSelectionContext, "mode" | "chooseMode"> | null,
): boolean {
  return context?.mode === "screenshot" && context.chooseMode === true;
}

export interface ChoiceActionLabel {
  text: string;
  ariaLabel: string;
  title: string;
}

/** "CommandOrControl+Shift+5" → "Ctrl+Shift+5", no estilo das teclas da barra. */
function keyLabel(accelerator: string): string {
  return formatHotkey(accelerator).split(" ").join("+");
}

/**
 * Rótulos de 30 s e Vídeo com o atalho configurado do modo (AC-select-then-choose-02).
 * Sem as configurações carregadas, a tecla fica de fora em vez de mostrar uma
 * que talvez não valha.
 */
export function choiceActionLabel(
  mode: ChoiceMode,
  hotkeys: HotkeySettings | null,
): ChoiceActionLabel {
  const sequence = mode === "recording";
  const text = sequence ? "30 s" : "Vídeo";
  const accelerator = hotkeys === null ? null : sequence ? hotkeys.recording : hotkeys.video;
  const key = accelerator === null ? "" : ` (${keyLabel(accelerator)})`;
  const what = sequence ? "prepara a sequência de 30 s" : "prepara o vídeo MP4";
  return {
    text,
    ariaLabel: `${sequence ? "Preparar 30 s" : "Preparar vídeo"}${key}`,
    title: `${text}: ${what} nesta região, sem começar a gravar${key}`,
  };
}

/** Status depois de soltar o mouse no fluxo de escolha (AC-select-then-choose-02/08). */
export function choiceAdjustingStatus(hasBackdrop: boolean): string {
  const base =
    "Região marcada. Nada foi gravado ainda. Copiar põe imagem e caminho no clipboard; Salvar grava e abre o editor; 30 s e Vídeo preparam a gravação sem começá-la.";
  return hasBackdrop
    ? base
    : `${base} Sem imagem congelada: o print sai da tela no momento de Copiar ou Salvar.`;
}

/** Status durante o arraste: não promete um modo só nem o editor (AC-select-then-choose-01). */
export function choiceReleaseStatus(): string {
  return "Solte o mouse para marcar a região e depois escolha o que fazer com ela; nada é gravado ainda.";
}

/** Nota da barra enquanto o backend arma a região escolhida. */
export const CHOICE_ARMING_NOTE = "Preparando a gravação na região…";

/**
 * Uma escolha só vale com a região marcada, livre e no tamanho mínimo: num
 * arraste, sem região ou com outra ação em andamento ela é ignorada
 * (RULE-select-then-choose-03).
 */
export function choiceAllowed(phase: AdjustPhase, region: PhysicalRect | null): boolean {
  return phase === "adjusting" && region !== null && regionMeetsMinimum(region);
}

export type ChoiceArmOutcome = { armed: true } | { armed: false; error: string };

/**
 * Arma a região ajustada no modo escolhido. Uma recusa devolve o motivo do
 * backend; a região continua marcada (AC-select-then-choose-08).
 */
export async function armRegionChoice(
  bridge: Pick<NativeBridge, "armRecording">,
  mode: ChoiceMode,
  selection: RegionSelection,
): Promise<ChoiceArmOutcome> {
  try {
    await bridge.armRecording(selection, mode);
    return { armed: true };
  } catch (error: unknown) {
    return {
      armed: false,
      error:
        error instanceof NativeBridgeError ? error.message : "A gravação não pôde ser preparada.",
    };
  }
}

/** O que o overlay entrega ao escolher 30 s ou Vídeo. */
export interface RegionChooserHost {
  current(): { phase: AdjustPhase; region: PhysicalRect | null };
  /** Seleção em pixels físicos da região atual, a mesma de Copiar e Salvar. */
  selection(): RegionSelection | null;
  /** Escolha aceita: bloqueia a barra com `CHOICE_ARMING_NOTE`. */
  pending(): void;
  armed(): void;
  failed(error: string): void;
}

/**
 * Escolha de 30 s ou Vídeo pelo clique ou pelo atalho do modo.
 * `pending` muda a fase antes de qualquer espera, então um segundo pedido
 * chegando junto já encontra a barra ocupada e arma nada.
 */
export function createRegionChooser(
  bridge: Pick<NativeBridge, "armRecording">,
  host: RegionChooserHost,
): (mode: ChoiceMode) => Promise<void> {
  return async (mode) => {
    const { phase, region } = host.current();
    const selection = choiceAllowed(phase, region) ? host.selection() : null;
    if (selection === null) {
      return;
    }
    host.pending();
    const outcome = await armRegionChoice(bridge, mode, selection);
    if (outcome.armed) {
      host.armed();
    } else {
      host.failed(outcome.error);
    }
  };
}

/** Estado do overlay quando chega `Ctrl+Shift+5/6` com a seleção do fluxo aberta. */
export interface ChoiceHotkeyState {
  phase: AdjustPhase;
  /** Trava dos modos com duração; no fluxo de escolha, ela é a fase `saving`. */
  busy: boolean;
  region: PhysicalRect | null;
}

/**
 * O que o atalho de 30 s ou de Vídeo faz no fluxo de escolha
 * (AC-select-then-choose-06). O backend já trouxe o overlay para a frente:
 *
 * - `arm`: a região está marcada e livre, e a tecla arma o modo dela;
 * - `focus`: sem região, num arraste, abaixo do mínimo ou com outra ação em
 *   andamento, o overlay só fica na frente e a região continua como está.
 */
export type ChoiceHotkeyIntent = "arm" | "focus";

export function choiceHotkeyIntent(state: ChoiceHotkeyState): ChoiceHotkeyIntent {
  return !state.busy && choiceAllowed(state.phase, state.region) ? "arm" : "focus";
}

/**
 * Liga o evento `capture-choose-mode` ao mesmo escolhedor do clique. `state`
 * devolve `null` fora do fluxo de escolha: a barra do print não ganha 30 s
 * nem Vídeo por atalho (AC-select-then-choose-10).
 */
export function createChoiceHotkeyHandler(
  choose: (mode: ChoiceMode) => Promise<void>,
  state: () => ChoiceHotkeyState | null,
): (mode: ChoiceMode) => Promise<void> {
  return async (mode) => {
    if (mode !== "recording" && mode !== "video") {
      return;
    }
    const current = state();
    if (current === null || choiceHotkeyIntent(current) !== "arm") {
      return;
    }
    await choose(mode);
  };
}
