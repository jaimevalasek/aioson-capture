import { describe, expect, it } from "vitest";

import {
  COPIED_TOAST_MS,
  type ToastTimers,
  copiedToastMarkup,
  createToastClock,
} from "./copied-toast";

function manualTimers() {
  const pending = new Map<number, { callback: () => void; ms: number }>();
  let next = 0;
  const timers: ToastTimers = {
    set(callback, ms) {
      next += 1;
      pending.set(next, { callback, ms });
      return next;
    },
    clear(handle) {
      pending.delete(handle);
    },
  };
  const fire = (): void => {
    for (const [handle, timer] of [...pending]) {
      pending.delete(handle);
      timer.callback();
    }
  };
  return { timers, pending, fire };
}

describe("copied confirmation", () => {
  // AC-adjustable-selection-08: "Copiado" com o caminho
  it("announces 'Copiado' as a status with room for the copied path", () => {
    const markup = copiedToastMarkup();
    expect(markup).toContain('role="status"');
    expect(markup).toContain("Copiado");
    expect(markup).toContain('data-role="copied-path"');
  });

  // AC-adjustable-selection-09: o operador sabe o que cada destino cola
  it("says the terminal pastes the quoted path and a chat or Paint pastes the image", () => {
    const markup = copiedToastMarkup();
    expect(markup).toContain("<b>Terminal</b> cola o caminho entre aspas.");
    expect(markup).toContain("<b>Chat ou Paint</b> cola a imagem.");
  });

  it("never interpolates the path into the markup", () => {
    expect(copiedToastMarkup()).not.toContain("${");
    expect(copiedToastMarkup()).not.toContain(".png");
  });
});

describe("copied confirmation timing", () => {
  it("hides itself once, after the prototype's 4.5 s", () => {
    const { timers, pending, fire } = manualTimers();
    let hidden = 0;
    const clock = createToastClock(timers, () => {
      hidden += 1;
    });

    clock.restart();
    expect([...pending.values()].map((timer) => timer.ms)).toEqual([COPIED_TOAST_MS]);
    expect(COPIED_TOAST_MS).toBe(4_500);
    fire();
    expect(hidden).toBe(1);
  });

  it("a second copy restarts the countdown instead of being hidden by the first", () => {
    const { timers, pending, fire } = manualTimers();
    let hidden = 0;
    const clock = createToastClock(timers, () => {
      hidden += 1;
    });

    clock.restart();
    clock.restart();
    expect(pending.size).toBe(1);
    fire();
    expect(hidden).toBe(1);
  });

  it("cancel drops the pending hide", () => {
    const { timers, pending } = manualTimers();
    const clock = createToastClock(timers, () => undefined);
    clock.restart();
    clock.cancel();
    expect(pending.size).toBe(0);
  });
});
