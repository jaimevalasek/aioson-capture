import type { AccountState, CaptureAsset, SequenceReview, VideoResult } from "./models";
import type { NativeBridge } from "./native-bridge";
import { AccountView, SIGNED_OUT, isConnected } from "./account";
import { CaptureEditor } from "./editor";
import { HistoryView, type HistoryMode } from "./history";
import { SequenceReviewView } from "./review";
import { VideoReadyView } from "./video-ready";

export class EditorWorkspace {
  readonly #root: HTMLElement;
  readonly #bridge: NativeBridge;
  #editor: CaptureEditor | null = null;
  #reviewView: SequenceReviewView | null = null;
  #historyView: HistoryView | null = null;
  #accountView: AccountView | null = null;
  #videoView: VideoReadyView | null = null;
  #review: SequenceReview | null = null;
  #account: AccountState = SIGNED_OUT;
  #unlisteners: Array<() => void> = [];
  #mounted = false;
  #viewRevision = 0;

  constructor(root: HTMLElement, bridge: NativeBridge) {
    this.#root = root;
    this.#bridge = bridge;
  }

  mount(): void {
    this.unmount();
    this.#mounted = true;
    this.#trackUnlisten(
      this.#bridge.onCaptureReady((asset) => {
        this.#review = null;
        this.#showEditor(asset);
      }),
    );
    this.#trackUnlisten(
      this.#bridge.onSequenceReady((review) => {
        this.#showReview(review);
      }),
    );
    this.#trackUnlisten(
      this.#bridge.onVideoReady((result) => {
        this.#showVideo(result);
      }),
    );
    this.#trackUnlisten(
      this.#bridge.onAccountChanged((account) => {
        this.#applyAccount(account);
      }),
    );
    void this.#restoreCurrentView();
  }

  unmount(): void {
    this.#mounted = false;
    this.#viewRevision += 1;
    this.#editor?.unmount();
    this.#editor = null;
    this.#reviewView?.unmount();
    this.#reviewView = null;
    this.#historyView?.unmount();
    this.#historyView = null;
    this.#accountView?.unmount();
    this.#accountView = null;
    this.#videoView?.unmount();
    this.#videoView = null;
    for (const unlisten of this.#unlisteners.splice(0)) {
      unlisten();
    }
  }

  async #restoreCurrentView(): Promise<void> {
    const revision = ++this.#viewRevision;
    try {
      const [account, snapshot, review, asset, video] = await Promise.all([
        this.#bridge.accountState(),
        this.#bridge.runtimeSnapshot(),
        this.#bridge.currentSequenceReview(),
        this.#bridge.currentAsset(),
        this.#bridge.currentVideoResult(),
      ]);
      if (!this.#mounted || revision !== this.#viewRevision) {
        return;
      }
      this.#account = account;
      // Sem sessão a janela principal abre direto na tela de entrada; com sessão
      // o comportamento atual é preservado.
      if (!isConnected(account)) {
        this.#showAccount();
        return;
      }
      if (snapshot.hasCurrentVideoResult && video !== null) {
        this.#showVideo(video);
      } else if (snapshot.hasCurrentSequenceReview && review !== null) {
        this.#showReview(review);
      } else {
        this.#showEditor(asset);
      }
    } catch {
      if (this.#mounted && revision === this.#viewRevision) {
        this.#showEditor(null);
      }
    }
  }

  /**
   * A sessão pode cair enquanto o app está aberto: quando isso acontece a tela
   * de entrada assume, e ao reconectar o usuário volta ao editor.
   */
  #applyAccount(account: AccountState): void {
    if (!this.#mounted) return;
    const wasConnected = isConnected(this.#account);
    this.#account = account;
    if (this.#accountView !== null) {
      this.#accountView.applyState(account);
      return;
    }
    if (wasConnected && !isConnected(account)) {
      this.#showAccount();
    }
  }

  #showAccount(): void {
    if (!this.#mounted) {
      return;
    }
    this.#viewRevision += 1;
    this.#editor?.unmount();
    this.#editor = null;
    this.#reviewView?.unmount();
    this.#reviewView = null;
    this.#historyView?.unmount();
    this.#historyView = null;
    this.#videoView?.unmount();
    this.#videoView = null;
    this.#accountView?.unmount();
    const view = new AccountView(this.#root, this.#bridge, {
      onBack: () => this.#leaveAccount(),
      onHotkeysRequested: () => this.#openHotkeysFromElsewhere(),
      onStorageRequested: () => this.#showHistory("editor", "settings"),
    });
    this.#accountView = view;
    view.mount(this.#account);
  }

  #leaveAccount(): void {
    void this.#bridge.currentAsset()
      .then((asset) => this.#showEditor(asset))
      .catch(() => this.#showEditor(null));
  }

  #showEditor(asset: CaptureAsset | null, openHotkeys = false): void {
    if (!this.#mounted) {
      return;
    }
    this.#viewRevision += 1;
    this.#reviewView?.unmount();
    this.#reviewView = null;
    this.#historyView?.unmount();
    this.#historyView = null;
    this.#accountView?.unmount();
    this.#accountView = null;
    this.#videoView?.unmount();
    this.#videoView = null;
    this.#editor?.unmount();
    const onReviewRequested = this.#review === null ? {} : {
      onReviewRequested: () => {
        if (this.#review !== null) {
          this.#showReview(this.#review);
        }
      },
    };
    const editor = new CaptureEditor(this.#root, this.#bridge, {
      listenForCaptureEvents: false,
      onHistoryRequested: () => this.#showHistory("editor"),
      onStorageRequested: () => this.#showHistory("editor", "settings"),
      onAccountRequested: () => this.#showAccount(),
      openHotkeysOnMount: openHotkeys,
      ...onReviewRequested,
    });
    this.#editor = editor;
    editor.mount();
    if (asset !== null) {
      void editor.setAsset(asset);
    }
  }

  #openHotkeysFromElsewhere(): void {
    void this.#bridge.currentAsset()
      .then((asset) => this.#showEditor(asset, true))
      .catch(() => this.#showEditor(null, true));
  }

  #showReview(review: SequenceReview): void {
    if (!this.#mounted) {
      return;
    }
    this.#viewRevision += 1;
    this.#review = review;
    this.#editor?.unmount();
    this.#editor = null;
    this.#historyView?.unmount();
    this.#historyView = null;
    this.#accountView?.unmount();
    this.#accountView = null;
    this.#videoView?.unmount();
    this.#videoView = null;
    this.#reviewView?.unmount();
    const view = new SequenceReviewView(this.#root, this.#bridge, review, {
      onEditFrame: (asset, currentReview) => {
        this.#review = currentReview;
        this.#showEditor(asset);
      },
      onReviewChanged: (currentReview) => {
        this.#review = currentReview;
      },
      onHistoryRequested: () => this.#showHistory("review"),
      onHotkeysRequested: () => this.#openHotkeysFromElsewhere(),
      onStorageRequested: () => this.#showHistory("review", "settings"),
      onAccountRequested: () => this.#showAccount(),
    });
    this.#reviewView = view;
    view.mount();
  }

  /**
   * O vídeo não passa pela revisão de frames: ela existe para escolher PNGs e
   * não tem o que decidir aqui (RULE-video-recording-13). Ao parar, a janela
   * principal mostra duração, tamanho e o path copiável.
   */
  #showVideo(result: VideoResult): void {
    if (!this.#mounted) {
      return;
    }
    this.#viewRevision += 1;
    this.#editor?.unmount();
    this.#editor = null;
    this.#reviewView?.unmount();
    this.#reviewView = null;
    this.#historyView?.unmount();
    this.#historyView = null;
    this.#accountView?.unmount();
    this.#accountView = null;
    this.#videoView?.unmount();
    const view = new VideoReadyView(this.#root, this.#bridge, result, {
      onHistoryRequested: () => this.#showHistory("editor"),
      onHotkeysRequested: () => this.#openHotkeysFromElsewhere(),
      onStorageRequested: () => this.#showHistory("editor", "settings"),
      onAccountRequested: () => this.#showAccount(),
    });
    this.#videoView = view;
    view.mount();
  }

  #showHistory(origin: "editor" | "review", initialMode: HistoryMode = "history"): void {
    if (!this.#mounted) {
      return;
    }
    this.#viewRevision += 1;
    this.#editor?.unmount();
    this.#editor = null;
    this.#reviewView?.unmount();
    this.#reviewView = null;
    this.#accountView?.unmount();
    this.#accountView = null;
    this.#videoView?.unmount();
    this.#videoView = null;
    this.#historyView?.unmount();
    const view = new HistoryView(this.#root, this.#bridge, {
      initialMode,
      onHotkeysRequested: () => this.#openHotkeysFromElsewhere(),
      onAccountRequested: () => this.#showAccount(),
      onBack: () => {
        if (origin === "review" && this.#review !== null) {
          this.#showReview(this.#review);
          return;
        }
        void this.#bridge.currentAsset()
          .then((asset) => this.#showEditor(asset))
          .catch(() => this.#showEditor(null));
      },
    });
    this.#historyView = view;
    view.mount();
  }

  #trackUnlisten(pending: Promise<() => void>): void {
    void pending.then((unlisten) => {
      if (!this.#mounted) {
        unlisten();
        return;
      }
      this.#unlisteners.push(unlisten);
    });
  }
}
