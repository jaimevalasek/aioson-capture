import { describe, expect, it } from "vitest";

import { cssToPhysicalScale, regionSelectionFor } from "./capture-overlay";
import type {
  ArmedRecording,
  CaptureSelectionContext,
  CaptureTarget,
  HotkeySettings,
  PhysicalRect,
  RegionSelection,
} from "./models";
import { NativeBridgeError } from "./native-bridge";
import { type AdjustPhase, cssRectFromPhysical } from "./region-adjust";
import {
  CHOICE_ARMING_NOTE,
  CHOOSE_FLOW_LABEL,
  type ChoiceMode,
  armRegionChoice,
  choiceActionLabel,
  choiceAdjustingStatus,
  choiceAllowed,
  choiceHotkeyIntent,
  choiceReleaseStatus,
  createChoiceHotkeyHandler,
  createRegionChooser,
  offersChoice,
} from "./region-choice";

const target: CaptureTarget = {
  id: "display-2",
  name: "Display 2",
  originX: 1920,
  originY: 0,
  width: 2560,
  height: 1080,
  scaleFactor: 1,
};

const customHotkeys: HotkeySettings = {
  launcher: "Ctrl+Alt+Space",
  screenshot: "Ctrl+Alt+4",
  recording: "CommandOrControl+Alt+7",
  video: "Ctrl+Alt+8",
};

const marked: PhysicalRect = { x: 101, y: 57, width: 641, height: 359 };

describe("entry of the select-and-choose flow", () => {
  it("names the hotkey action as the flow it opens", () => {
    expect(CHOOSE_FLOW_LABEL).toBe("Selecionar e escolher");
  });

  // AC-select-then-choose-01: a barra do outro display também traz 30 s e Vídeo.
  it("AC-select-then-choose-01 offers the choice only in the flow's selection, on any display", () => {
    const flow: CaptureSelectionContext = {
      mode: "screenshot",
      target,
      displayCount: 2,
      chooseMode: true,
    };
    const otherDisplay: CaptureSelectionContext = {
      ...flow,
      target: { ...target, id: "display-1", originX: 0, width: 1920 },
      backdrop: { id: 7, width: 1920, height: 1080 },
    };
    expect(offersChoice(flow)).toBe(true);
    expect(offersChoice(otherDisplay)).toBe(true);

    // D3: o print de `Ctrl+Shift+4`, do launcher e da bandeja não muda.
    expect(offersChoice({ mode: "screenshot" })).toBe(false);
    expect(offersChoice({ mode: "screenshot", chooseMode: false })).toBe(false);
    expect(offersChoice({ mode: "video", chooseMode: true })).toBe(false);
    expect(offersChoice(null)).toBe(false);
  });

  // AC-select-then-choose-01: os textos da seleção não prometem um modo só nem o editor.
  it("AC-select-then-choose-01 keeps the drag status neutral about the mode", () => {
    const status = choiceReleaseStatus();
    expect(status).toContain("nada é gravado");
    expect(status).not.toMatch(/editor|Copiar ou Salvar|gravação começa/);
  });
});

describe("labels of 30 s and Video", () => {
  // AC-select-then-choose-02: nome acessível e tooltip com o atalho configurado.
  it("AC-select-then-choose-02 carries the configured hotkey of each mode", () => {
    const sequence = choiceActionLabel("recording", customHotkeys);
    expect(sequence.text).toBe("30 s");
    expect(sequence.ariaLabel).toBe("Preparar 30 s (Ctrl+Alt+7)");
    expect(sequence.title).toMatch(/^30 s: .*sem começar a gravar \(Ctrl\+Alt\+7\)$/);

    const video = choiceActionLabel("video", customHotkeys);
    expect(video.text).toBe("Vídeo");
    expect(video.ariaLabel).toBe("Preparar vídeo (Ctrl+Alt+8)");
    expect(video.title).toMatch(/^Vídeo: .*sem começar a gravar \(Ctrl\+Alt\+8\)$/);
  });

  it("AC-select-then-choose-02 leaves a key out until the configured one is known", () => {
    for (const mode of ["recording", "video"] as const) {
      const label = choiceActionLabel(mode, null);
      expect(label.ariaLabel).not.toMatch(/\(/);
      expect(label.title).not.toMatch(/Ctrl|\(/);
    }
  });

  // O nome acessível contém o texto visível (o leitor de tela e a voz batem).
  it("keeps the visible text inside the accessible name", () => {
    for (const mode of ["recording", "video"] as const) {
      const label = choiceActionLabel(mode, customHotkeys);
      expect(label.ariaLabel.toLowerCase()).toContain(label.text.toLowerCase());
    }
  });
});

describe("status of the marked region in the flow", () => {
  // AC-select-then-choose-02: nada foi gravado, e 30 s e Vídeo preparam sem começar.
  it("AC-select-then-choose-02 says nothing was written and that 30 s and Video only prepare", () => {
    const status = choiceAdjustingStatus(true);
    expect(status).toContain("Nada foi gravado ainda.");
    expect(status).toContain("30 s e Vídeo preparam a gravação sem começá-la.");
    expect(status).not.toContain("Sem imagem congelada");
  });

  // AC-select-then-choose-08: sem imagem congelada, o print sai da tela ao vivo.
  it("AC-select-then-choose-08 warns that without a frozen image the print comes from the live screen", () => {
    expect(choiceAdjustingStatus(false)).toContain(
      "Sem imagem congelada: o print sai da tela no momento de Copiar ou Salvar.",
    );
  });
});

describe("a choice only acts on a free marked region", () => {
  // RULE-select-then-choose-03 / AC-select-then-choose-02
  it.each<[AdjustPhase, PhysicalRect | null, boolean]>([
    ["adjusting", marked, true],
    ["adjusting", { ...marked, width: 11 }, false],
    ["adjusting", null, false],
    ["selecting", null, false],
    ["drawing", marked, false],
    ["saving", marked, false],
  ])("phase %s with region %j → %s", (phase, region, allowed) => {
    expect(choiceAllowed(phase, region)).toBe(allowed);
  });
});

interface FakeOverlay {
  phase: AdjustPhase;
  region: PhysicalRect | null;
  error: string | null;
  note: string | null;
  armedCount: number;
}

function armedFor(selection: RegionSelection, mode: ChoiceMode): ArmedRecording {
  return {
    mode,
    target,
    region: selection.rect,
  };
}

/** Bridge que registra cada armado e responde quando o teste mandar. */
function recordingBridge(outcome: () => Promise<void> = () => Promise.resolve()) {
  const calls: Array<{ selection: RegionSelection; mode: ChoiceMode | undefined }> = [];
  return {
    calls,
    bridge: {
      async armRecording(selection: RegionSelection, mode?: ChoiceMode): Promise<ArmedRecording> {
        calls.push({ selection, mode });
        await outcome();
        return armedFor(selection, mode ?? "recording");
      },
    },
  };
}

/** O overlay do jeito que `capture-overlay.ts` liga o escolhedor. */
function overlayHost(overlay: FakeOverlay, context: CaptureSelectionContext) {
  const viewport = { width: 2560, height: 1080 };
  return {
    current: () => ({ phase: overlay.phase, region: overlay.region }),
    selection: () =>
      overlay.region === null
        ? null
        : regionSelectionFor(
            context,
            cssRectFromPhysical(overlay.region, cssToPhysicalScale(context.target, viewport)),
            viewport,
          ),
    pending: () => {
      overlay.phase = "saving";
      overlay.error = null;
      overlay.note = CHOICE_ARMING_NOTE;
    },
    armed: () => {
      overlay.phase = "selecting";
      overlay.region = null;
      overlay.note = null;
      overlay.armedCount += 1;
    },
    failed: (error: string) => {
      overlay.phase = "adjusting";
      overlay.error = error;
      overlay.note = null;
    },
  };
}

const flowContext: CaptureSelectionContext = {
  mode: "screenshot",
  target,
  displayCount: 2,
  chooseMode: true,
};

const freshOverlay = (): FakeOverlay => ({
  phase: "adjusting",
  region: { ...marked },
  error: null,
  note: null,
  armedCount: 0,
});

describe("choosing 30 s or Video arms the adjusted region", () => {
  // AC-select-then-choose-04 / AC-select-then-choose-05
  it.each<ChoiceMode>(["recording", "video"])(
    "AC-select-then-choose-04/05 sends the adjusted region with the %s mode",
    async (mode) => {
      const overlay = freshOverlay();
      const { bridge, calls } = recordingBridge();
      await createRegionChooser(bridge, overlayHost(overlay, flowContext))(mode);

      expect(calls).toEqual([
        {
          mode,
          selection: { targetId: "display-2", rect: { x: 1920 + 101, y: 57, width: 641, height: 359 } },
        },
      ]);
      expect(overlay.armedCount).toBe(1);
      expect(overlay.region).toBeNull();
    },
  );

  // AC-select-then-choose-04: a barra fica bloqueada com o texto do preparo até a resposta.
  it("AC-select-then-choose-04 locks the bar with the arming note while the backend answers", async () => {
    const overlay = freshOverlay();
    let answer!: () => void;
    const { bridge } = recordingBridge(() => new Promise<void>((resolve) => (answer = resolve)));
    const pending = createRegionChooser(bridge, overlayHost(overlay, flowContext))("video");

    expect(overlay.phase).toBe("saving");
    expect(overlay.note).toBe(CHOICE_ARMING_NOTE);
    answer();
    await pending;
    expect(overlay.phase).toBe("selecting");
  });

  // RULE-select-then-choose-03: clique e atalho quase juntos armam um modo só.
  it("RULE-select-then-choose-03 arms once when two choices arrive together", async () => {
    const overlay = freshOverlay();
    let answer!: () => void;
    const { bridge, calls } = recordingBridge(
      () => new Promise<void>((resolve) => (answer = resolve)),
    );
    const choose = createRegionChooser(bridge, overlayHost(overlay, flowContext));

    const first = choose("recording");
    const second = choose("video");
    answer();
    await Promise.all([first, second]);

    expect(calls.map((call) => call.mode)).toEqual(["recording"]);
    expect(overlay.armedCount).toBe(1);
  });

  // AC-select-then-choose-02: sem região, abaixo do mínimo ou num arraste, nada arma.
  it.each<[string, Partial<FakeOverlay>]>([
    ["nothing marked", { phase: "selecting", region: null }],
    ["drawing", { phase: "drawing" }],
    ["below the minimum", { region: { ...marked, height: 11 } }],
    ["another action running", { phase: "saving" }],
  ])("AC-select-then-choose-02 ignores a choice with %s", async (_case, patch) => {
    const overlay = { ...freshOverlay(), ...patch };
    const { bridge, calls } = recordingBridge();
    await createRegionChooser(bridge, overlayHost(overlay, flowContext))("video");
    expect(calls).toEqual([]);
    expect(overlay.armedCount).toBe(0);
  });

  // AC-select-then-choose-08: a recusa mantém a região marcada com o motivo do backend.
  it("AC-select-then-choose-08 keeps the region marked with the backend's reason", async () => {
    const overlay = freshOverlay();
    const { bridge } = recordingBridge(() =>
      Promise.reject(
        new NativeBridgeError({
          code: "window_failed",
          message: "O painel de gravação não pôde ser aberto.",
          recoverable: true,
        }),
      ),
    );
    await createRegionChooser(bridge, overlayHost(overlay, flowContext))("recording");

    expect(overlay).toMatchObject({
      phase: "adjusting",
      region: marked,
      error: "O painel de gravação não pôde ser aberto.",
      note: null,
      armedCount: 0,
    });
  });

  it("AC-select-then-choose-08 explains an unexpected failure without announcing success", async () => {
    await expect(
      armRegionChoice(
        { armRecording: () => Promise.reject(new Error("ipc closed")) },
        "video",
        { targetId: "display-2", rect: marked },
      ),
    ).resolves.toEqual({ armed: false, error: "A gravação não pôde ser preparada." });
  });

  // AC-select-then-choose-08: depois da recusa, a mesma região pode ser armada de novo.
  it("AC-select-then-choose-08 lets the operator choose again after a refusal", async () => {
    const overlay = freshOverlay();
    let refuse = true;
    const { bridge, calls } = recordingBridge(() =>
      refuse ? Promise.reject(new Error("first")) : Promise.resolve(),
    );
    const choose = createRegionChooser(bridge, overlayHost(overlay, flowContext));

    await choose("video");
    refuse = false;
    await choose("video");

    expect(calls).toHaveLength(2);
    expect(calls[1]?.selection).toEqual(calls[0]?.selection);
    expect(overlay.armedCount).toBe(1);
  });
});

describe("mode hotkeys on the flow's selection", () => {
  // AC-select-then-choose-06: com a região marcada e livre a tecla arma; sem região,
  // num arraste, abaixo do mínimo ou ocupado, o overlay só fica na frente.
  it.each<[string, AdjustPhase, boolean, PhysicalRect | null, "arm" | "focus"]>([
    ["a free marked region", "adjusting", false, marked, "arm"],
    ["nothing marked yet", "selecting", false, null, "focus"],
    ["a drag in progress", "drawing", false, marked, "focus"],
    ["Copy, Save or arming running", "saving", false, marked, "focus"],
    ["the duration lock on", "adjusting", true, marked, "focus"],
    ["a region below the minimum", "adjusting", false, { ...marked, width: 11 }, "focus"],
  ])("AC-select-then-choose-06 with %s → %s", (_case, phase, busy, region, intent) => {
    expect(choiceHotkeyIntent({ phase, busy, region })).toBe(intent);
  });

  const hotkeyHandler = (overlay: FakeOverlay, inFlow = true) => {
    const { bridge, calls } = recordingBridge();
    const choose = createRegionChooser(bridge, overlayHost(overlay, flowContext));
    const fromHotkey = createChoiceHotkeyHandler(choose, () =>
      inFlow ? { phase: overlay.phase, busy: false, region: overlay.region } : null,
    );
    return { calls, choose, fromHotkey };
  };

  it.each<ChoiceMode>(["recording", "video"])(
    "AC-select-then-choose-06 the %s hotkey arms the marked region through the click's path",
    async (mode) => {
      const overlay = freshOverlay();
      const { calls, fromHotkey } = hotkeyHandler(overlay);
      await fromHotkey(mode);

      expect(calls).toEqual([
        {
          mode,
          selection: { targetId: "display-2", rect: { x: 1920 + 101, y: 57, width: 641, height: 359 } },
        },
      ]);
      expect(overlay.armedCount).toBe(1);
    },
  );

  it("AC-select-then-choose-06 a hotkey before any region is marked arms nothing", async () => {
    const overlay = { ...freshOverlay(), phase: "selecting" as const, region: null };
    const { calls, fromHotkey } = hotkeyHandler(overlay);
    await fromHotkey("video");
    expect(calls).toEqual([]);
    expect(overlay.armedCount).toBe(0);
  });

  // AC-select-then-choose-10: a barra do print não ganha 30 s nem Vídeo pelo atalho.
  it("AC-select-then-choose-10 a hotkey outside the flow arms nothing", async () => {
    const overlay = freshOverlay();
    const { calls, fromHotkey } = hotkeyHandler(overlay, false);
    await fromHotkey("recording");
    expect(calls).toEqual([]);
  });

  it("ignores a payload that is not a duration mode", async () => {
    const overlay = freshOverlay();
    const { calls, fromHotkey } = hotkeyHandler(overlay);
    await fromHotkey("screenshot" as ChoiceMode);
    expect(calls).toEqual([]);
  });

  // RULE-select-then-choose-03: atalho e clique, ou dois atalhos, quase juntos.
  it.each<[string, (h: ReturnType<typeof hotkeyHandler>) => Array<Promise<void>>]>([
    ["two hotkeys", (h) => [h.fromHotkey("recording"), h.fromHotkey("video")]],
    ["a hotkey and a click", (h) => [h.fromHotkey("video"), h.choose("recording")]],
    ["a click and a hotkey", (h) => [h.choose("recording"), h.fromHotkey("video")]],
  ])("RULE-select-then-choose-03 %s close together arm one mode", async (_case, race) => {
    const overlay = freshOverlay();
    const handler = hotkeyHandler(overlay);
    await Promise.all(race(handler));
    expect(handler.calls).toHaveLength(1);
    expect(overlay.armedCount).toBe(1);
  });
});
