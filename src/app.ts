import type { AppSurface } from "./models";
import { mountArmedHud } from "./armed-overlay";
import { mountCaptureOverlay } from "./capture-overlay";
import { mountCopiedToast } from "./copied-toast";
import { CHOOSE_FLOW_LABEL } from "./hotkeys";
import { isNativeRuntime, nativeBridge, type NativeBridge } from "./native-bridge";
import { mountQuickLauncher } from "./quick-launcher";
import { mountRecordingHud } from "./recording-overlay";
import { mountVideoHud } from "./video-overlay";
import { EditorWorkspace } from "./workspace";

export const PLAY_PREVIEW_MESSAGE =
  "Este preview apresenta a interface. Captura, tray, atalhos e clipboard exigem o aplicativo Windows instalado.";

export function surfaceFromUrl(url: string): AppSurface {
  const surface = new URL(url).searchParams.get("surface");
  return surface === "launcher" || surface === "capture" || surface === "recording" || surface === "editor"
    ? surface
    : "editor";
}

function renderPlayPreview(root: HTMLElement): void {
  root.className = "surface surface--play-preview";
  root.innerHTML = `
    <section class="play-preview" aria-labelledby="preview-title">
      <header class="play-preview__header">
        <div class="brand-lockup">
          <span class="brand-lockup__mark" aria-hidden="true"></span>
          <div>
            <p class="eyebrow">AIOSON CAPTURE</p>
            <h1 id="preview-title">Captura rápida, contexto limpo</h1>
          </div>
        </div>
        <span class="runtime-badge">PREVIEW DO PLAY</span>
      </header>
      <div class="play-preview__body">
        <div class="play-preview__copy">
          <span class="evidence-reticle" aria-hidden="true"></span>
          <h2>O caminho nativo permanece no Windows</h2>
          <p>${PLAY_PREVIEW_MESSAGE}</p>
          <div class="shortcut-strip" aria-label="Atalhos planejados">
            <span><kbd>Ctrl Shift Space</kbd> ${CHOOSE_FLOW_LABEL}</span>
            <span><kbd>Ctrl Shift 4</kbd> screenshot</span>
            <span><kbd>Ctrl Shift 5</kbd> sequência</span>
          </div>
        </div>
        <aside class="play-preview__contract">
          <p class="eyebrow">FLUXO NATIVO</p>
          <ol>
            <li><span>01</span> Arrastar região livre</li>
            <li><span>02</span> Gravar PNG atômico</li>
            <li><span>03</span> Revisar e copiar path</li>
          </ol>
          <p class="contract-note">Nenhum screenshot falso é produzido neste ambiente.</p>
        </aside>
      </div>
    </section>
  `;
}

/**
 * A janela `recording` serve aos dois modos que têm duração, e eles precisam de
 * HUDs diferentes: o de sequência mostra progresso rumo a 30 frames, que no
 * vídeo seria uma promessa falsa (RULE-video-recording-08).
 *
 * Os dois são montados uma vez, cada um no seu contêiner, e só a visibilidade
 * troca. Montar sob demanda perderia o evento que abre a sessão — a janela é
 * pré-aquecida muito antes de qualquer gravação começar — e desmontar e remontar
 * a cada gravação recriaria os listeners a cada ciclo.
 */
export type RecordingPanel = "armed" | "sequence" | "video" | "copied";

export function mountRecordingSurface(root: HTMLElement, bridge: NativeBridge): void {
  root.replaceChildren();
  const armedHost = document.createElement("div");
  const sequenceHost = document.createElement("div");
  const videoHost = document.createElement("div");
  const copiedHost = document.createElement("div");
  armedHost.hidden = true;
  videoHost.hidden = true;
  copiedHost.hidden = true;
  root.append(armedHost, sequenceHost, videoHost, copiedHost);

  // O painel armado vem antes dos HUDs de gravação: a região é marcada, e só
  // o Iniciar (botão, Enter ou atalho do modo) troca para o HUD do modo.
  const armedHud = mountArmedHud(armedHost, bridge);
  mountRecordingHud(sequenceHost, bridge);
  mountVideoHud(videoHost, bridge);
  // O "Copiado" usa esta janela porque ela já fica fora das capturas.
  const copiedToast = mountCopiedToast(copiedHost);

  const show = (panel: RecordingPanel): void => {
    armedHost.hidden = panel !== "armed";
    sequenceHost.hidden = panel !== "sequence";
    videoHost.hidden = panel !== "video";
    copiedHost.hidden = panel !== "copied";
    armedHud.setActive(panel === "armed");
    if (panel !== "copied") {
      copiedToast.hide();
    }
  };

  void bridge.onCaptureCopied((copied) => {
    show("copied");
    copiedToast.show(copied);
  });

  void bridge.onRecordingArmed((armed) => {
    show("armed");
    armedHud.arm(armed);
  });
  void bridge.onRecordingDisarmed(() => show("sequence"));
  void bridge.onSequenceStarted(() => show("sequence"));
  void bridge.onVideoStarted(() => show("video"));
  // Depois de encerrar, a janela volta ao HUD de sequência: é o estado neutro,
  // e a janela é escondida pelo backend logo em seguida de qualquer forma.
  void bridge.onVideoFinished(() => show("sequence"));

  // A janela pode ser reaberta com uma região armada ou uma gravação em curso.
  void Promise.all([bridge.activeArmedRecording(), bridge.activeVideoSession()])
    .then(([armed, session]) => {
      if (armed !== null) {
        show("armed");
        armedHud.arm(armed);
      } else {
        show(session !== null ? "video" : "sequence");
      }
    })
    .catch(() => undefined);
}

export async function mountApp(
  root: HTMLElement,
  bridge: NativeBridge = nativeBridge,
): Promise<void> {
  if (!isNativeRuntime()) {
    document.documentElement.dataset.surface = "play-preview";
    renderPlayPreview(root);
    return;
  }

  const surface = surfaceFromUrl(window.location.href);
  document.documentElement.dataset.surface = surface;
  switch (surface) {
    case "launcher":
      mountQuickLauncher(root, bridge);
      break;
    case "capture":
      mountCaptureOverlay(root, bridge);
      break;
    case "recording":
      mountRecordingSurface(root, bridge);
      break;
    case "editor": {
      const workspace = new EditorWorkspace(root, bridge);
      workspace.mount();
      break;
    }
  }
}
