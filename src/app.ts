import type { AppSurface } from "./models";
import { mountCaptureOverlay } from "./capture-overlay";
import { isNativeRuntime, nativeBridge, type NativeBridge } from "./native-bridge";
import { mountQuickLauncher } from "./quick-launcher";
import { mountRecordingHud } from "./recording-overlay";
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
            <span><kbd>Ctrl Shift Space</kbd> launcher</span>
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
      mountRecordingHud(root, bridge);
      break;
    case "editor": {
      const workspace = new EditorWorkspace(root, bridge);
      workspace.mount();
      break;
    }
  }
}
