import { webview } from '@kit.ArkWeb';
import { EngineKindName } from '../common/EngineKind';
import { NEW_TAB_URL, isNewTabUrl } from '../common/NewTabPage';

/**
 * Per-tab ArkWeb session: owns a WebviewController and mirrors URL/history
 * for the Harmony chrome. Isolated from Servo XComponent surfaces.
 */
export class ArkWebSession {
  readonly tabId: number;
  readonly controller: webview.WebviewController = new webview.WebviewController();
  url: string = '';
  canGoBack: boolean = false;
  canGoForward: boolean = false;

  constructor(tabId: number) {
    this.tabId = tabId;
  }

  load(url: string): void {
    const target = url.trim();
    if (target.length === 0) {
      return;
    }
    // ArkWeb cannot load the servo: protocol; show the bundled start page instead.
    if (isNewTabUrl(target)) {
      this.url = NEW_TAB_URL;
      try {
        this.controller.loadUrl($rawfile('newtab.html'));
      } catch (e) {
        console.warn(`ArkWebSession[${this.tabId}] newtab load deferred: ${String(e)}`);
      }
      return;
    }
    this.url = target;
    try {
      this.controller.loadUrl(target);
    } catch (e) {
      // Controller may not be attached to a Web node yet; src binding still applies.
      console.warn(`ArkWebSession[${this.tabId}] loadUrl deferred: ${String(e)}`);
    }
  }

  reload(): void {
    if (this.url.length === 0) {
      return;
    }
    if (isNewTabUrl(this.url)) {
      this.load(NEW_TAB_URL);
      return;
    }
    try {
      this.controller.refresh();
    } catch (e) {
      console.warn(`ArkWebSession[${this.tabId}] refresh failed: ${String(e)}`);
    }
  }

  goBack(): boolean {
    try {
      if (this.controller.accessBackward()) {
        this.controller.backward();
        return true;
      }
    } catch (e) {
      console.warn(`ArkWebSession[${this.tabId}] backward failed: ${String(e)}`);
    }
    return false;
  }

  goForward(): boolean {
    try {
      if (this.controller.accessForward()) {
        this.controller.forward();
        return true;
      }
    } catch (e) {
      console.warn(`ArkWebSession[${this.tabId}] forward failed: ${String(e)}`);
    }
    return false;
  }

  syncHistory(): void {
    try {
      this.canGoBack = this.controller.accessBackward();
      this.canGoForward = this.controller.accessForward();
    } catch (_e) {
      // Not attached yet.
    }
  }
}

/**
 * Lazy map of tab id → ArkWeb session. Created on first switch to ArkWeb.
 */
export class ArkWebSessionStore {
  private sessions: Map<number, ArkWebSession> = new Map();

  getOrCreate(tabId: number): ArkWebSession {
    let session = this.sessions.get(tabId);
    if (!session) {
      session = new ArkWebSession(tabId);
      this.sessions.set(tabId, session);
    }
    return session;
  }

  get(tabId: number): ArkWebSession | undefined {
    return this.sessions.get(tabId);
  }

  remove(tabId: number): void {
    this.sessions.delete(tabId);
  }

  clear(): void {
    this.sessions.clear();
  }
}

/** Per-tab preferred / active engine kind. Defaults to Servo. */
export class TabEngineMap {
  private kinds: Map<number, EngineKindName> = new Map();

  get(tabId: number): EngineKindName {
    return this.kinds.get(tabId) ?? 'Servo';
  }

  set(tabId: number, kind: EngineKindName): void {
    this.kinds.set(tabId, kind);
  }

  remove(tabId: number): void {
    this.kinds.delete(tabId);
  }
}
