import { describe, expect, it } from "vitest";

import { CHROME_NO_DRAG_SELECTOR, appChromeMarkup, maximizeControlCopy } from "./chrome";

describe("barra de título do app", () => {
  it("mantém as três ações de captura na barra, com rótulo acessível no ícone", () => {
    const markup = appChromeMarkup({ windowControls: true });
    expect(markup).toContain('data-action="chrome-capture"');
    expect(markup).toContain('data-action="chrome-recording"');
    expect(markup).toContain('data-action="chrome-video"');
    // Só ícone: sem `aria-label` o botão não teria nome nenhum.
    expect(markup).toContain('aria-label="Nova captura"');
    expect(markup).toContain('aria-label="Gravar 30 s"');
    expect(markup).toContain('aria-label="Gravar vídeo"');
    expect(markup).toContain('title="Nova captura');
    expect(markup).toContain('title="Gravar 30 s');
    expect(markup).toContain('title="Gravar vídeo MP4');
    expect(markup).toContain('<span>Gravar vídeo</span>');
  });

  it("desenha os três controles de janela só no runtime nativo", () => {
    const native = appChromeMarkup({ windowControls: true });
    expect(native).toContain('data-action="window-minimize"');
    expect(native).toContain('data-action="window-maximize"');
    expect(native).toContain('data-action="window-close"');

    const browser = appChromeMarkup({ windowControls: false });
    expect(browser).not.toContain("window-minimize");
    // As ações de captura ficam: elas não dependem da janela nativa.
    expect(browser).toContain('data-action="chrome-capture"');
    expect(browser).toContain('data-action="chrome-video"');
  });

  it("descreve a ação do botão do meio, não o estado da janela", () => {
    expect(maximizeControlCopy(false).label).toBe("Maximizar");
    expect(maximizeControlCopy(true).label).toBe("Restaurar");
  });
});

describe("área de arrasto da barra", () => {
  it("exclui do arrasto tudo que consome o próprio clique", () => {
    for (const interactive of ["button", "a", "input", "select", "textarea", "summary"]) {
      expect(CHROME_NO_DRAG_SELECTOR).toContain(interactive);
    }
    expect(CHROME_NO_DRAG_SELECTOR).toContain("[data-no-drag]");
  });

  it("marca o grupo dos controles inteiro, inclusive o vão entre os botões", () => {
    // Sem isso, arrastar a janela pelo espaço entre minimizar e fechar
    // funcionaria — e um deslize no gesto fecharia o app.
    expect(appChromeMarkup({ windowControls: true }))
      .toContain('class="app-chrome__window" data-no-drag');
  });

  it("usa botão de verdade nas ações, para a exclusão do arrasto valer", () => {
    const markup = appChromeMarkup({ windowControls: true });
    expect(markup).toContain('<button class="chrome-button" data-action="chrome-capture"');
    expect(markup).toContain('<button class="chrome-button" data-action="chrome-recording"');
    expect(markup).toContain('<button class="chrome-button chrome-button--video" data-action="chrome-video"');
  });
});
