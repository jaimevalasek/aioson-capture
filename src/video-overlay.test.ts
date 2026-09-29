import { describe, expect, it } from "vitest";

import {
  audioChipCopy,
  audioChipHint,
  audioChipState,
  audioSourceLabel,
  videoClock,
  videoClosingCopy,
  videoDiskLabel,
  videoDiskWarningCopy,
  videoHudMarkup,
  videoPauseAction,
  videoPauseStatus,
} from "./video-overlay";
import { recordingHudMarkup } from "./recording-overlay";
import type { AudioSourceState } from "./models";

/** Tags de abertura que declaram `data-tauri-drag-region`. */
function dragRegionTags(markup: string): string[] {
  return markup.match(/<[a-z][^>]*data-tauri-drag-region[^>]*>/g) ?? [];
}

function source(overrides: Partial<AudioSourceState> = {}): AudioSourceState {
  return {
    source: "microphone",
    available: true,
    muted: false,
    detail: null,
    ...overrides,
  };
}

describe("video hud", () => {
  /** AC-video-recording-20: o comando fica pendente até o worker confirmar. */
  it("names pause, pending and resume states without claiming early success", () => {
    const markup = videoHudMarkup();
    expect(markup).toContain('data-action="pause"');
    expect(markup).toContain('data-action="stop"');
    expect(markup).toContain('data-action="cancel"');
    expect(markup).toContain('aria-live="polite"');
    expect(videoPauseAction("recording")).toBe("Pausar");
    expect(videoPauseAction("pausing")).toBe("Pausando…");
    expect(videoPauseStatus("pausing")).toBe("Pausando…");
    expect(videoPauseAction("paused")).toBe("Continuar");
    expect(videoPauseStatus("paused")).toContain("congelado");
    expect(videoPauseStatus("resuming")).toBe("Continuando…");
    expect(videoPauseStatus("closing")).toContain("Encerrando");
    expect(videoPauseStatus("recording")).toBeNull();
  });
  /**
   * AC-video-recording-09 / RULE-video-recording-08: o relógio cresce e não tem
   * denominador. Um "00:12 / 05:00" prometeria um teto que não existe.
   */
  it("shows running time without ever naming an end", () => {
    expect(videoClock(0)).toBe("00:00");
    expect(videoClock(72_400)).toBe("01:12");
    expect(videoClock(600_000)).toBe("10:00");
    // Passar de uma hora continua sendo tempo corrido, não erro nem estouro.
    expect(videoClock(3_723_000)).toBe("1:02:03");
    for (const value of [0, 72_400, 600_000, 3_723_000]) {
      expect(videoClock(value)).not.toContain("/");
    }
  });

  it("never reports negative time from a clock that went backwards", () => {
    expect(videoClock(-5_000)).toBe("00:00");
  });

  /** A outra grandeza que cresce: o que já está no disco. */
  it("shows the bytes already written in a unit the operator reads at a glance", () => {
    expect(videoDiskLabel(0)).toBe("0 B");
    expect(videoDiskLabel(900)).toBe("900 B");
    expect(videoDiskLabel(2_048)).toBe("2.0 KB");
    expect(videoDiskLabel(5 * 1024 * 1024)).toBe("5.0 MB");
    expect(videoDiskLabel(300 * 1024 * 1024)).toBe("300 MB");
  });

  /** AC-video-recording-10: os dois gestos anunciam o encerramento em curso. */
  it("states what is happening while the recording closes", () => {
    expect(videoClosingCopy("stop")).toContain("Parando");
    expect(videoClosingCopy("cancel")).toContain("Cancelando");
    // Cancelar precisa dizer que o arquivo não fica; é o que o distingue de Parar.
    expect(videoClosingCopy("cancel")).toContain("descartando");
    expect(videoClosingCopy("stop")).not.toContain("descartando");
  });

  /** BR-video-recording-05: o aviso chega antes de o disco encher. */
  it("warns about disk space while there is still time to act", () => {
    const copy = videoDiskWarningCopy();
    expect(copy).toContain("encerra sozinha");
    expect(copy).toContain("preservando");
  });
});

describe("audio chips", () => {
  it("names each source in the project language", () => {
    expect(audioSourceLabel("system")).toBe("Sistema");
    expect(audioSourceLabel("microphone")).toBe("Microfone");
  });

  /**
   * RULE-video-recording-03: indisponível vence mudo. Uma fonte que não existe
   * não pode ser silenciada, e mostrar "mudo" esconderia o motivo real.
   */
  it("shows an absent source as unavailable even when it was muted before", () => {
    expect(audioChipState(source({ available: false, muted: true }))).toBe("unavailable");
    expect(audioChipCopy(source({ available: false, muted: true }))).toBe("Microfone indisponível");
  });

  it("distinguishes active, muted and unavailable", () => {
    expect(audioChipState(source())).toBe("active");
    expect(audioChipState(source({ muted: true }))).toBe("muted");
    expect(audioChipState(source({ available: false }))).toBe("unavailable");
    expect(audioChipCopy(source())).toBe("Microfone");
    expect(audioChipCopy(source({ muted: true }))).toBe("Microfone mudo");
  });

  /** A fonte indisponível carrega o motivo que veio do sistema operacional. */
  it("passes the system reason through instead of inventing one", () => {
    const blocked = source({
      available: false,
      detail: "O Windows está bloqueando o acesso ao microfone.",
    });
    expect(audioChipHint(blocked)).toBe("O Windows está bloqueando o acesso ao microfone.");
  });

  it("falls back to a plain reason when the system gave none", () => {
    expect(audioChipHint(source({ available: false }))).toContain("não está disponível");
  });

  /** AC-video-recording-05: o chip diz o que o clique vai fazer. */
  it("promises the mute action only for a source that exists", () => {
    expect(audioChipHint(source())).toBe("Silenciar o microfone");
    expect(audioChipHint(source({ muted: true }))).toBe("Voltar a gravar o microfone");
    expect(audioChipHint(source({ source: "system" }))).toBe("Silenciar o sistema");
  });
});

describe("hud drag region", () => {
  /**
   * O operador arrasta o HUD para fora do caminho. É o gesto nativo do Tauri, e
   * não um `pointermove` próprio.
   */
  it("offers a drag surface on both huds", () => {
    expect(dragRegionTags(videoHudMarkup()).length).toBeGreaterThan(0);
    expect(dragRegionTags(recordingHudMarkup()).length).toBeGreaterThan(0);
  });

  /**
   * O invariante que quebraria em silêncio: o Tauri arrasta quando o **alvo** do
   * evento carrega o atributo, então marcar um botão trocaria o clique por um
   * arraste. `Parar` e `Cancelar` são os únicos gestos de encerramento que o HUD
   * tem (AC-video-recording-10), e os chips são o mudo por fonte
   * (AC-video-recording-05).
   */
  it("never turns a clickable element into a drag handle", () => {
    for (const markup of [videoHudMarkup(), recordingHudMarkup()]) {
      for (const tag of dragRegionTags(markup)) {
        expect(tag).not.toContain("data-action=");
        expect(tag).not.toContain("audio-chips");
        expect(tag.startsWith("<button")).toBe(false);
      }
    }
  });

  /** A estrutura que o resto do HUD consulta por `data-role` continua intacta. */
  it("keeps the roles the hud reads after the markup moved", () => {
    const video = videoHudMarkup();
    for (const role of ["hud", "clock", "disk", "audio", "status"]) {
      expect(video).toContain(`data-role="${role}"`);
    }
    const sequence = recordingHudMarkup();
    for (const role of ["hud", "clock", "progress", "count", "status"]) {
      expect(sequence).toContain(`data-role="${role}"`);
    }
  });
});
