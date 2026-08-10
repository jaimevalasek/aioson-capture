import type { CaptureAsset, SequenceReview } from "./models";
import type { NativeBridge } from "./native-bridge";
import { CaptureEditor } from "./editor";
import { HistoryView, type HistoryMode } from "./history";
import { SequenceReviewView } from "./review";

export class EditorWorkspace {
  readonly #root: HTMLElement;
  readonly #bridge: NativeBridge;
  #editor: CaptureEditor | null = null;
  #reviewView: SequenceReviewView | null = null;
  #historyView: HistoryView | null = null;
  #review: SequenceReview | null = null;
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
    for (const unlisten of this.#unlisteners.splice(0)) {
      unlisten();
    }
  }

  async #restoreCurrentView(): Promise<void> {
    const revision = ++this.#viewRevision;
    try {
      const [snapshot, review, asset] = await Promise.all([
        this.#bridge.runtimeSnapshot(),
        this.#bridge.currentSequenceReview(),
        this.#bridge.currentAsset(),
      ]);
      if (!this.#mounted || revision !== this.#viewRevision) {
        return;
      }
      if (snapshot.hasCurrentSequenceReview && review !== null) {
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

  #showEditor(asset: CaptureAsset | null, openHotkeys = false): void {
    if (!this.#mounted) {
      return;
    }
    this.#viewRevision += 1;
    this.#reviewView?.unmount();
    this.#reviewView = null;
    this.#historyView?.unmount();
    this.#historyView = null;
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
    });
    this.#reviewView = view;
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
    this.#historyView?.unmount();
    const view = new HistoryView(this.#root, this.#bridge, {
      initialMode,
      onHotkeysRequested: () => this.#openHotkeysFromElsewhere(),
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
