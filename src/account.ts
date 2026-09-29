import type { AccountState } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError, isNativeRuntime } from "./native-bridge";
import { closeSettingsMenu, settingsMenuMarkup } from "./editor";
import { appChromeMarkup, wireAppChrome } from "./chrome";

/** Planos de plataforma que dão direito ao pacote AIOSON. A decisão é do servidor;
 * aqui o rótulo apenas nomeia o que a conta já traz. */
const PLAN_LABELS: Record<string, string> = {
  free: "Gratuito",
  dev: "DEV",
  pro: "PRO",
  business: "BUSINESS",
};

export function planLabel(plan: string): string {
  const normalized = plan.trim().toLowerCase();
  return PLAN_LABELS[normalized] ?? plan.trim().toUpperCase();
}

export interface AccountHeadline {
  title: string;
  copy: string;
  tone: "neutral" | "warning";
}

/**
 * O estado da sessão é o que a tela comunica primeiro. `revoked` não é o mesmo
 * que sair: quem foi recusado precisa saber que a credencial caiu do lado do
 * servidor.
 */
export function accountHeadline(state: AccountState): AccountHeadline {
  if (state.session === "connected" && state.account !== null) {
    return {
      title: "Conta conectada",
      copy: `${state.account.email} · plano ${planLabel(state.account.plan)}`,
      tone: "neutral",
    };
  }
  if (state.session === "revoked") {
    return {
      title: "Sessão encerrada",
      copy: "O aioson.com recusou a credencial deste app. Entre novamente para continuar capturando.",
      tone: "warning",
    };
  }
  return {
    title: "Entrar na conta AIOSON",
    copy: "O Aioson Capture é uma ferramenta do pacote de assinatura. Use o mesmo email e senha do aioson.com.",
    tone: "neutral",
  };
}

export type SignInActionKind = "none" | "open-site" | "retry";

export interface SignInFailure {
  code: string;
  message: string;
  action: SignInActionKind;
}

const SIGN_IN_ACTIONS: Record<string, SignInActionKind> = {
  invalid_credentials: "none",
  invalid_request: "none",
  account_inactive: "open-site",
  service_unavailable: "retry",
  rate_limited: "retry",
  credential_revoked: "none",
};

/**
 * AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-02: credencial inválida, conta inativa e
 * servidor indisponível chegam com códigos distintos e levam a ações distintas.
 * A senha sempre é limpa, independente do motivo.
 */
export function signInFailure(error: unknown): SignInFailure {
  if (error instanceof NativeBridgeError) {
    return {
      code: error.code,
      message: error.message,
      action: SIGN_IN_ACTIONS[error.code] ?? "retry",
    };
  }
  return {
    code: "sign_in_failed",
    message: "A entrada não foi concluída. Tente novamente.",
    action: "retry",
  };
}

export function isConnected(state: AccountState): boolean {
  return state.session === "connected" && state.account !== null;
}

export const SIGNED_OUT: AccountState = { session: "signedOut", account: null };

/** Segundos mostrados antes de a tela de entrada dar lugar ao app. */
export const SIGN_IN_REDIRECT_SECONDS = 3;

/**
 * A contagem existe para o usuário ver que deu certo antes de a tela trocar. Ao
 * chegar em zero o texto para de prometer e passa a descrever, porque a troca já
 * está acontecendo.
 */
export function redirectCountdownCopy(secondsLeft: number): string {
  if (secondsLeft <= 0) {
    return "Abrindo o app…";
  }
  return `Tudo certo. Abrindo o app em ${secondsLeft}…`;
}

export const AIOSON_ACCOUNT_URL = "https://aioson.com/dashboard";

interface AccountViewOptions {
  onBack: () => void;
  onHotkeysRequested?: () => void;
  onStorageRequested?: () => void;
}

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

/**
 * Superfície de entrada e de conta conectada, montada pelo `EditorWorkspace` na
 * mesma raiz das demais views.
 */
export class AccountView {
  readonly #root: HTMLElement;
  readonly #bridge: NativeBridge;
  readonly #options: AccountViewOptions;
  #state: AccountState = SIGNED_OUT;
  #email = "";
  #failure: SignInFailure | null = null;
  #status = "";
  #busy = false;
  #mounted = false;
  #abortController: AbortController | null = null;
  #redirectSeconds: number | null = null;
  #redirectTimer: ReturnType<typeof setInterval> | null = null;

  constructor(root: HTMLElement, bridge: NativeBridge, options: AccountViewOptions) {
    this.#root = root;
    this.#bridge = bridge;
    this.#options = options;
  }

  mount(initial: AccountState | null = null): void {
    this.unmount();
    this.#mounted = true;
    this.#abortController = new AbortController();
    const signal = this.#abortController.signal;
    this.#root.addEventListener("click", (event) => this.#handleClick(event), { signal });
    this.#root.addEventListener("input", (event) => this.#handleInput(event), { signal });
    this.#root.addEventListener("submit", (event) => this.#handleSubmit(event), { signal });
    wireAppChrome(this.#root, this.#bridge, {
      onCapture: () => void this.#bridge.beginRegionCapture().catch(() => undefined),
      onRecord: () => void this.#bridge.beginRecording().catch(() => undefined),
      onVideo: () => void this.#bridge.beginVideoRecording().catch(() => undefined),
    }, signal);
    if (initial !== null) {
      this.#state = initial;
    }
    this.#render();
    if (initial === null) {
      void this.#load();
    }
  }

  unmount(): void {
    this.#mounted = false;
    this.#abortController?.abort();
    this.#abortController = null;
    this.#stopRedirect();
  }

  applyState(state: AccountState): void {
    this.#state = state;
    if (state.session === "connected") {
      this.#failure = null;
    }
    if (this.#mounted) {
      this.#render();
    }
  }

  async #load(): Promise<void> {
    try {
      const state = await this.#bridge.accountState();
      if (!this.#mounted) return;
      this.#state = state;
    } catch {
      if (!this.#mounted) return;
      this.#state = SIGNED_OUT;
    }
    this.#render();
  }

  #render(): void {
    if (!this.#mounted) return;
    this.#root.className = "surface surface--editor";
    const headline = accountHeadline(this.#state);
    this.#root.innerHTML = `
      <section class="account-shell" aria-labelledby="account-title">
        ${appChromeMarkup({ windowControls: isNativeRuntime() })}
        <header class="editor-topbar">
          <div class="brand-lockup"><span class="brand-lockup__mark" aria-hidden="true"></span><div><p class="eyebrow">CONTA AIOSON</p><h1 id="account-title">Acesso do assinante</h1></div></div>
          <div class="editor-topbar__actions">
            <button class="button button--primary" data-action="account-back" type="button">Voltar</button>
            ${settingsMenuMarkup()}
          </div>
        </header>
        <main class="account-panel" data-tone="${headline.tone}">
          <div class="account-panel__intro">
            <h2>${escapeHtml(headline.title)}</h2>
            <p>${escapeHtml(headline.copy)}</p>
          </div>
          ${isConnected(this.#state) ? this.#connectedPanel() : this.#signInForm()}
        </main>
        <footer class="editor-statusbar"><span data-tone="${this.#failure === null ? "neutral" : "error"}" aria-live="polite">${escapeHtml(this.#statusLine())}</span><span>Local · a captura nunca sai da máquina</span></footer>
      </section>
    `;
    if (!isConnected(this.#state) && !this.#busy) {
      // Primeiro uso começa pelo email; depois de uma recusa o foco volta para a
      // senha, que acabou de ser limpa.
      const field = this.#email.trim().length === 0 ? "email" : "password";
      this.#root.querySelector<HTMLInputElement>(`[data-field="${field}"]`)?.focus();
    }
  }

  #statusLine(): string {
    if (this.#failure !== null) return this.#failure.message;
    if (this.#busy) return "Falando com o aioson.com…";
    if (this.#redirectSeconds !== null) return redirectCountdownCopy(this.#redirectSeconds);
    return this.#status;
  }

  /**
   * Só conta quando a própria tela conduziu a entrada. Uma sessão que já existia
   * ao montar não deve empurrar o usuário para fora da tela que ele abriu de
   * propósito pelo menu de configurações.
   */
  #startRedirect(): void {
    this.#stopRedirect();
    this.#redirectSeconds = SIGN_IN_REDIRECT_SECONDS;
    this.#redirectTimer = setInterval(() => {
      if (this.#redirectSeconds === null) return;
      this.#redirectSeconds -= 1;
      this.#render();
      if (this.#redirectSeconds <= 0) {
        this.#finishRedirect();
      }
    }, 1_000);
  }

  #stopRedirect(): void {
    if (this.#redirectTimer !== null) {
      clearInterval(this.#redirectTimer);
      this.#redirectTimer = null;
    }
    this.#redirectSeconds = null;
  }

  #finishRedirect(): void {
    this.#stopRedirect();
    if (this.#mounted) {
      this.#options.onBack();
    }
  }

  #signInForm(): string {
    const failure = this.#failure;
    return `<form class="account-form" data-role="sign-in-form">
      <label><span>Email</span><input data-field="email" type="email" autocomplete="username" value="${escapeHtml(this.#email)}" ${this.#busy ? "disabled" : ""} /></label>
      <label><span>Senha</span><input data-field="password" type="password" autocomplete="current-password" value="" ${this.#busy ? "disabled" : ""} /></label>
      ${failure === null ? "" : `<p class="account-form__error" role="alert" data-role="sign-in-error">${escapeHtml(failure.message)}</p>`}
      <div class="account-form__actions">
        <button class="button button--primary" data-action="account-sign-in" type="submit" ${this.#busy ? "disabled" : ""}>${this.#busy ? "Entrando…" : "Entrar"}</button>
        ${failure?.action === "open-site" ? '<button class="button button--secondary" data-action="account-open-site" type="button">Abrir aioson.com</button>' : ""}
        ${failure?.action === "retry" ? '<button class="button button--secondary" data-action="account-sign-in" type="button">Tentar novamente</button>' : ""}
      </div>
      <p class="account-form__note">A senha não é gravada em lugar nenhum. O app troca por um token identificado como “Aioson Capture” no painel do aioson.com, e você pode revogá-lo por lá quando quiser.</p>
    </form>`;
  }

  #connectedPanel(): string {
    const account = this.#state.account;
    if (account === null) return "";
    return `<div class="account-connected" data-role="connected-account">
      <dl>
        <div><dt>Email</dt><dd>${escapeHtml(account.email)}</dd></div>
        <div><dt>Plano</dt><dd>${escapeHtml(planLabel(account.plan))}</dd></div>
        <div><dt>Identidade</dt><dd><code>${escapeHtml(account.userId)}</code></dd></div>
      </dl>
      <div class="account-connected__actions">
        ${this.#redirectSeconds === null ? "" : '<button class="button button--primary" data-action="account-continue" type="button">Ir agora</button>'}
        <button class="button button--secondary" data-action="account-sign-out" type="button" ${this.#busy ? "disabled" : ""}>Sair da conta</button>
      </div>
    </div>`;
  }

  #handleInput(event: Event): void {
    const input = event.target instanceof HTMLInputElement ? event.target : null;
    if (input?.dataset.field === "email") {
      this.#email = input.value;
    }
  }

  #handleSubmit(event: Event): void {
    if (event.target instanceof HTMLFormElement && event.target.dataset.role === "sign-in-form") {
      event.preventDefault();
      void this.#signIn();
    }
  }

  #handleClick(event: Event): void {
    const action = event.target instanceof Element
      ? event.target.closest<HTMLElement>("[data-action]")
      : null;
    switch (action?.dataset.action) {
      case "account-back": this.#options.onBack(); return;
      case "account-sign-in":
        // O submit do formulário já cobre o botão primário; o secundário é fora dele.
        if (action.getAttribute("type") === "button") {
          event.preventDefault();
          void this.#signIn();
        }
        return;
      case "account-continue": this.#finishRedirect(); return;
      case "account-sign-out": void this.#signOut(); return;
      case "account-open-site": void this.#openAccountPage(); return;
      case "open-hotkeys": closeSettingsMenu(this.#root); this.#options.onHotkeysRequested?.(); return;
      case "open-storage": closeSettingsMenu(this.#root); this.#options.onStorageRequested?.(); return;
      case "open-account": closeSettingsMenu(this.#root); return;
      default: return;
    }
  }

  async #signIn(): Promise<void> {
    if (this.#busy) return;
    const password = this.#root.querySelector<HTMLInputElement>('[data-field="password"]')?.value ?? "";
    const email = this.#email.trim();
    this.#busy = true;
    this.#failure = null;
    this.#render();
    try {
      const state = await this.#bridge.accountSignIn(email, password);
      if (!this.#mounted) return;
      this.#state = state;
      this.#status = "Conta conectada.";
      if (isConnected(state)) {
        this.#startRedirect();
      }
    } catch (error: unknown) {
      if (!this.#mounted) return;
      // Nenhuma sessão parcial: o estado só muda quando o servidor confirma.
      this.#failure = signInFailure(error);
    } finally {
      if (this.#mounted) {
        this.#busy = false;
        this.#render();
      }
    }
  }

  async #openAccountPage(): Promise<void> {
    try {
      await this.#bridge.openAiosonUrl(AIOSON_ACCOUNT_URL);
    } catch (error: unknown) {
      if (!this.#mounted) return;
      this.#failure = signInFailure(error);
      this.#render();
    }
  }

  async #signOut(): Promise<void> {
    if (this.#busy) return;
    // Sair durante a contagem cancela a ida ao editor: o usuário mudou de ideia.
    this.#stopRedirect();
    this.#busy = true;
    this.#render();
    try {
      const state = await this.#bridge.accountSignOut();
      if (!this.#mounted) return;
      this.#state = state;
      this.#status = "Sessão encerrada neste computador.";
      this.#failure = null;
    } catch (error: unknown) {
      if (!this.#mounted) return;
      this.#failure = signInFailure(error);
    } finally {
      if (this.#mounted) {
        this.#busy = false;
        this.#render();
      }
    }
  }
}
