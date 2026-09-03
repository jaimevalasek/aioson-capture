import { describe, expect, it } from "vitest";

import {
  autostartCopy,
  bulkConfirmCopy,
  filterHistoryItems,
  historyEmptyMessage,
  historyPreviewCaption,
  historyPreviewFrame,
  historyPreviewPosition,
  itemIsKept,
  itemIsPlayable,
  itemIsUsable,
  trashPurgeMessage,
  videoDetailLabel,
} from "./history";
import type { CatalogItem } from "./models";

function item(id: string, kind: "screenshot" | "sequence", path: string, kept = false, trashed = false): CatalogItem {
  return {
    id,
    title: kind === "sequence" ? "Sequência de login" : "Screenshot",
    kind,
    createdAtMs: id === "new" ? 2 : 1,
    trashedAtMs: trashed ? 10 : null,
    pendingDelete: false,
    permanentPaths: [],
    frames: [{
      id: `${id}-frame`, index: 1, offsetMs: 0, removed: false, edited: false, missing: false,
      asset: { id: `${id}-asset`, path, width: 10, height: 10, kept, createdAtMs: 1, expiresAtMs: kept ? null : 10 },
    }],
  };
}

describe("local history", () => {
  const items = [
    item("old", "screenshot", "C:\\captures\\erro visual.png"),
    item("new", "sequence", "C:\\captures\\login\\frame 01.png", true),
    item("trash", "screenshot", "C:\\captures\\trash.png", false, true),
  ];

  it("searches title and path while keeping newest first", () => {
    expect(filterHistoryItems(items, "login", "all").map((entry) => entry.id)).toEqual(["new"]);
    expect(filterHistoryItems(items, "captures", "all").map((entry) => entry.id)).toEqual(["new", "old"]);
  });

  it("separates screenshots, sequences, Keep and trash", () => {
    expect(filterHistoryItems(items, "", "screenshots").map((entry) => entry.id)).toEqual(["old"]);
    expect(filterHistoryItems(items, "", "sequences").map((entry) => entry.id)).toEqual(["new"]);
    expect(filterHistoryItems(items, "", "keep").map((entry) => entry.id)).toEqual(["new"]);
    expect(filterHistoryItems(items, "", "trash").map((entry) => entry.id)).toEqual(["trash"]);
    expect(itemIsKept(items[1]!)).toBe(true);
  });

  it("distinguishes first use from no filter results", () => {
    expect(historyEmptyMessage(0, "", "all")).toContain("primeira captura");
    expect(historyEmptyMessage(3, "missing", "all")).toContain("filtros");
  });

  it("shows the configured screenshot hotkey in the first-use hint", () => {
    expect(historyEmptyMessage(0, "", "all", "Ctrl Shift 7")).toContain("Ctrl Shift 7");
    // Sem configuração carregada a dica fica genérica, nunca uma tecla fixa errada.
    expect(historyEmptyMessage(0, "", "all")).toContain("o atalho de captura");
  });
});

describe("abrir no visualizador", () => {
  /** O duplo clique alcança linhas que o botão mostra desabilitadas. */
  it("recusa item na lixeira", () => {
    expect(itemIsUsable(item("ok", "screenshot", "C:\\captures\\a.png"))).toBe(true);
    expect(itemIsUsable(item("no", "screenshot", "C:\\captures\\a.png", false, true))).toBe(false);
  });

  it("recusa item sem nenhum frame desenhável", () => {
    const gone = item("gone", "screenshot", "C:\\captures\\a.png");
    gone.frames[0]!.missing = true;
    expect(itemIsUsable(gone)).toBe(false);

    const dropped = item("dropped", "sequence", "C:\\captures\\b.png");
    dropped.frames[0]!.removed = true;
    expect(itemIsUsable(dropped)).toBe(false);
  });

  it("aceita item com pelo menos um frame utilizável", () => {
    const partial = item("partial", "sequence", "C:\\captures\\c.png");
    partial.frames.push({ ...partial.frames[0]!, id: "second", index: 2, missing: true });
    expect(itemIsUsable(partial)).toBe(true);
  });
});

describe("history hover preview", () => {
  const row = { top: 300, left: 200, right: 620, height: 62 };
  const panel = { width: 420, height: 360 };
  const viewport = { width: 1_280, height: 800 };

  it("anchors beside the row and centers it vertically", () => {
    expect(historyPreviewPosition(row, panel, viewport)).toEqual({ left: 632, top: 151 });
  });

  it("flips to the left when the right side has no room", () => {
    expect(historyPreviewPosition({ ...row, left: 700, right: 1_000 }, panel, viewport).left).toBe(268);
  });

  it("keeps the panel inside the window for the first and last rows", () => {
    expect(historyPreviewPosition({ ...row, top: 0 }, panel, viewport).top).toBe(12);
    expect(historyPreviewPosition({ ...row, top: 780 }, panel, viewport).top).toBe(428);
    expect(historyPreviewPosition(row, panel, { width: 360, height: 800 }).left).toBe(12);
  });

  it("previews the first usable frame and describes the capture", () => {
    const sequence: CatalogItem = {
      ...item("seq", "sequence", "C:\\captures\\frame 01.png"),
      frames: [
        { ...item("seq", "sequence", "C:\\captures\\frame 01.png").frames[0]!, id: "f1", index: 1, missing: true },
        { ...item("seq", "sequence", "C:\\captures\\frame 02.png").frames[0]!, id: "f2", index: 2 },
      ],
    };
    expect(historyPreviewFrame(sequence)?.id).toBe("f2");
    expect(historyPreviewCaption(sequence)).toContain("Sequência · 2 frames · frame 02");
    expect(historyPreviewCaption(sequence)).toContain("10 × 10");
  });

  it("reports a missing PNG instead of fake dimensions", () => {
    const broken = item("broken", "screenshot", "C:\\captures\\erro.png");
    broken.frames[0]!.missing = true;
    expect(historyPreviewFrame(broken)).toBeNull();
    expect(historyPreviewCaption(broken)).toContain("PNG ausente");
  });
});

describe("iniciar com o Windows", () => {
  /** AC-SUBSCRIBER-GATE-AUTOSTART-CONTROL-01: o texto descreve o estado real. */
  it("descreve ligado e desligado de formas distintas", () => {
    const on = autostartCopy({ enabled: true, lastError: null });
    const off = autostartCopy({ enabled: false, lastError: null });
    expect(on.tone).toBe("neutral");
    expect(off.tone).toBe("neutral");
    expect(on.summary).toContain("tray");
    expect(on.summary).not.toBe(off.summary);
  });

  /** AC-SUBSCRIBER-GATE-AUTOSTART-CONTROL-02: recusa do sistema aparece como erro. */
  it("mostra o motivo da recusa em vez de fingir que ligou", () => {
    const refused = autostartCopy({
      enabled: false,
      lastError: "O Windows recusou registrar a inicialização automática.",
    });
    expect(refused.tone).toBe("error");
    expect(refused.summary).toContain("recusou");
  });

  it("não afirma nada enquanto o registro não foi lido", () => {
    expect(autostartCopy(null).summary).toContain("Lendo");
    expect(autostartCopy(null).tone).toBe("neutral");
  });
});

describe("bulk cleanup", () => {
  const catalog = [
    item("old", "screenshot", "C:\\captures\\erro visual.png"),
    item("new", "sequence", "C:\\captures\\login\\frame 01.png", true),
    item("trash", "screenshot", "C:\\captures\\trash.png", false, true),
  ];

  it("sends to the trash only what the active filter lists", () => {
    expect(filterHistoryItems(catalog, "", "screenshots").map((entry) => entry.id)).toEqual(["old"]);
    expect(filterHistoryItems(catalog, "login", "all").map((entry) => entry.id)).toEqual(["new"]);
  });

  it("warns that emptying the trash is irreversible and spares permanent copies", () => {
    const copy = bulkConfirmCopy("empty-trash", 3);
    expect(copy.tone).toBe("danger");
    expect(copy.title).toContain("3 itens");
    expect(copy.body).toContain("Keep");
    expect(copy.body).toContain("permanentes");
    expect(copy.body).toContain("desfazer");
  });

  it("presents the trash move as reversible and singular-aware", () => {
    const copy = bulkConfirmCopy("trash-listed", 1);
    expect(copy.tone).toBe("neutral");
    expect(copy.title).toContain("1 item ");
    expect(copy.body).toContain("restaurar");
  });

  it("summarizes what the purge deleted, skipped and could not remove", () => {
    expect(trashPurgeMessage({
      deletedItems: 0, deletedFiles: 0, missingFiles: 0, pendingFiles: 0, items: [],
    })).toContain("já estava vazia");
    expect(trashPurgeMessage({
      deletedItems: 2, deletedFiles: 3, missingFiles: 1, pendingFiles: 0, items: [],
    })).toBe("2 itens apagados · 3 PNGs removidos · 1 arquivo já ausente.");
    expect(trashPurgeMessage({
      deletedItems: 0, deletedFiles: 0, missingFiles: 0, pendingFiles: 1, items: [],
    })).toContain("1 arquivo em uso; tente novamente");
  });
});

// ---------------------------------------------------------------------------
// AC-video-recording-11 / AC-video-recording-19 — o vídeo na biblioteca
// ---------------------------------------------------------------------------

function videoItem(
  id: string,
  status: "recording" | "ready" | "partial" = "ready",
  durationMs = 72_000,
): CatalogItem {
  return {
    id,
    title: status === "recording" ? "Vídeo · gravando" : "Vídeo · 1:12",
    kind: "video",
    createdAtMs: 3,
    trashedAtMs: null,
    pendingDelete: false,
    permanentPaths: [],
    frames: [{
      id: `${id}-frame`, index: 1, offsetMs: 0, removed: false, edited: false, missing: false,
      asset: {
        id: `${id}-asset`,
        path: `C:\captures\capture-20260902-120000-${id}.mp4`,
        width: 1280, height: 720, kept: false, createdAtMs: 3, expiresAtMs: 90_000,
      },
    }],
    video: {
      region: { x: 0, y: 0, width: 1280, height: 720 },
      durationMs,
      sizeBytes: 5 * 1024 * 1024,
      status,
      failure: null,
      audioSources: [],
    },
  };
}

describe("video in the library", () => {
  const library = [
    item("shot", "screenshot", "C:\captures\erro.png"),
    item("seq", "sequence", "C:\captures\login\frame 01.png"),
    videoItem("clip"),
  ];

  it("filters videos apart from screenshots and sequences", () => {
    expect(filterHistoryItems(library, "", "videos").map((entry) => entry.id)).toEqual(["clip"]);
    // O filtro de vídeo não pode arrastar os outros tipos junto, nem sumir do "Tudo".
    expect(filterHistoryItems(library, "", "screenshots").map((entry) => entry.id)).toEqual(["shot"]);
    expect(filterHistoryItems(library, "", "sequences").map((entry) => entry.id)).toEqual(["seq"]);
    expect(filterHistoryItems(library, "", "all")).toHaveLength(3);
  });

  it("finds a video by its path like any other asset", () => {
    expect(filterHistoryItems(library, ".mp4", "all").map((entry) => entry.id)).toEqual(["clip"]);
  });

  it("shows duration and size instead of pixel dimensions alone", () => {
    expect(videoDetailLabel(videoItem("clip"))).toBe("Vídeo · 1:12 · 5.0 MB");
  });

  /** RULE-video-recording-08: o rótulo não promete duração que ainda não existe. */
  it("never states a duration while the recording is still running", () => {
    expect(videoDetailLabel(videoItem("live", "recording"))).toBe("Vídeo · gravando");
  });

  /** Uma queda no meio deixa o arquivo sem duração; "0:00" diria que nada foi gravado. */
  it("says a crashed recording was interrupted instead of claiming zero seconds", () => {
    expect(videoDetailLabel(videoItem("crashed", "partial", 0))).toBe("Vídeo · interrompido · 5.0 MB");
  });

  it("captions the preview with the video label, not with Screenshot", () => {
    const caption = historyPreviewCaption(videoItem("clip"));
    expect(caption).toContain("Vídeo · 1:12");
    expect(caption).toContain("1280 × 720");
    expect(caption).not.toContain("Screenshot");
  });

  /** AC-video-recording-19: vídeo tem destino próprio; imagem, não. */
  it("routes only video to the system player", () => {
    expect(itemIsPlayable(videoItem("clip"))).toBe(true);
    expect(itemIsPlayable(item("shot", "screenshot", "C:\captures\erro.png"))).toBe(false);
    expect(itemIsPlayable(item("seq", "sequence", "C:\captures\a.png"))).toBe(false);
  });

  it("keeps a video subject to keep and trash exactly like a png", () => {
    const kept = videoItem("clip");
    kept.frames[0]!.asset.kept = true;
    expect(itemIsKept(kept)).toBe(true);
    expect(itemIsUsable(videoItem("clip"))).toBe(true);
  });
});
