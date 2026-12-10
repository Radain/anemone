import { api } from '../api';
import { translate, type TranslationKey } from '../i18n';
import type { UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppManifest,
  AppState,
  CustomTheme,
  FloatingRect,
  PendingApp,
  ProcLogLine,
  ProcessStatus,
  RegisteredApp,
  TerminalDockPosition,
  TerminalSession,
  ThemeMode,
  WorkspaceConfig,
  WorkspaceSnapshot,
  WorkspaceWindow,
} from '../types';

const DEFAULT_CONFIG: WorkspaceConfig = {
  theme: 'dark',
  activeTheme: null,
  barExpanded: true,
  language: 'en',
  terminalDock: 'bottom',
  terminalHeight: 260,
  terminalWidth: 440,
  windowGap: 6,
  customTokens: {},
};

class AnemoneStore {
  rootPath = $state('');
  serverUrl = $state('');
  config = $state<WorkspaceConfig>({ ...DEFAULT_CONFIG });
  apps = $state<RegisteredApp[]>([]);
  pendingApps = $state<PendingApp[]>([]);
  themes = $state<CustomTheme[]>([]);
  selectedTag = $state<string | null>(null);

  windows = $state<WorkspaceWindow[]>([]);
  activeWindowUid = $state<string | null>(null);
  isInteracting = $state(false);
  tileDrag = $state<{ sourceUid: string; targetUid: string | null } | null>(null);

  // Terminal dock state (not persisted; always mounted while sessions exist)
  terminalOpen = $state(false);
  terminalSessions = $state<TerminalSession[]>([]);
  activeTerminalId = $state<string | null>(null);

  // Tiling split fractions (percentages) for customizable grid sizes
  colRatios = $state<number[]>([]);
  rowRatios = $state<number[]>([]);

  runningProcesses = $state<Record<string, ProcessStatus>>({});
  procLogs = $state<Record<string, ProcLogLine[]>>({});

  // Modal states
  settingsOpen = $state(false);
  createAppOpen = $state(false);
  githubImportOpen = $state(false);
  editingManifest = $state<{ folderName: string; manifest: AppManifest; isNew: boolean } | null>(
    null
  );
  errorBanner = $state<string | null>(null);

  private nextZ = 25;
  private termCounter = 1;
  private iframeRegistry = new Map<string, HTMLIFrameElement>();
  private unlisteners: UnlistenFn[] = [];
  private appliedTokenKeys = new Set<string>();
  private themeCacheBust = 0;

  t = (key: TranslationKey): string => translate(this.config.language, key);

  get activeCustomTheme(): CustomTheme | null {
    const id = this.config.activeTheme;
    if (!id) return null;
    return this.themes.find((t) => t.id === id) ?? null;
  }

  get effectiveBaseTheme(): ThemeMode {
    const custom = this.activeCustomTheme;
    if (custom) return custom.base;
    return this.config.theme === 'light' ? 'light' : 'dark';
  }

  get allTags(): string[] {
    const set = new Set<string>();
    for (const app of this.apps) {
      for (const tag of app.manifest.tags) {
        const clean = tag.trim();
        if (clean) set.add(clean);
      }
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b));
  }

  get filteredApps(): RegisteredApp[] {
    if (!this.selectedTag) return this.apps;
    return this.apps.filter((a) => a.manifest.tags.includes(this.selectedTag!));
  }

  get tiledWindows(): WorkspaceWindow[] {
    return this.windows.filter((w) => !w.background && w.mode === 'tiled');
  }

  get floatingWindows(): WorkspaceWindow[] {
    return this.windows.filter((w) => !w.background && w.mode === 'floating');
  }

  get backgroundWindows(): WorkspaceWindow[] {
    return this.windows.filter((w) => w.background);
  }

  private handleGlobalError = (event: ErrorEvent): void => {
    this.errorBanner = event.message || String(event.error || 'Unexpected UI error');
  };

  private handleUnhandledRejection = (event: PromiseRejectionEvent): void => {
    this.errorBanner =
      event.reason instanceof Error ? event.reason.message : String(event.reason);
  };

  async init(): Promise<void> {
    window.addEventListener('error', this.handleGlobalError);
    window.addEventListener('unhandledrejection', this.handleUnhandledRejection);
    window.addEventListener('message', this.handleIframeMessage);

    if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) {
      this.errorBanner =
        'Anemone must be opened in its desktop window (run Start-Anemone.bat or "npm run tauri dev"), not in a web browser.';
      return;
    }

    try {
      const snap = await api.getWorkspaceSnapshot();
      this.applySnapshot(snap);

      const procs = await api.listRunningProcesses();
      const map: Record<string, ProcessStatus> = {};
      for (const p of procs) map[p.appId] = p;
      this.runningProcesses = map;
    } catch (err) {
      this.errorBanner = String(err);
    }

    this.unlisteners.push(
      await api.onProcLog(({ appId, stream, line }) => {
        const list = this.procLogs[appId] ?? [];
        const next = [...list, { stream, line, ts: Date.now() }];
        this.procLogs[appId] = next.length > 400 ? next.slice(next.length - 400) : next;
      }),

      await api.onProcExit(({ appId }) => {
        const next = { ...this.runningProcesses };
        delete next[appId];
        this.runningProcesses = next;
      })
    );
  }

  dispose(): void {
    window.removeEventListener('error', this.handleGlobalError);
    window.removeEventListener('unhandledrejection', this.handleUnhandledRejection);
    window.removeEventListener('message', this.handleIframeMessage);
    for (const unlisten of this.unlisteners) {
      unlisten();
    }
    this.unlisteners = [];
  }

  private handleIframeMessage = (event: MessageEvent): void => {
    const data = event.data;
    if (!data || typeof data !== 'object') return;

    if (data.type === 'anemone:ready') {
      for (const frame of this.iframeRegistry.values()) {
        if (frame.contentWindow === event.source) {
          frame.contentWindow?.postMessage(
            { type: 'anemone:theme', theme: this.effectiveBaseTheme },
            '*'
          );
          break;
        }
      }
    } else if (data.type === 'anemone:bus:emit' && typeof data.channel === 'string') {
      const packet = {
        type: 'anemone:bus',
        from: typeof data.from === 'string' ? data.from : 'unknown',
        channel: data.channel,
        payload: data.payload,
      };
      for (const frame of this.iframeRegistry.values()) {
        frame.contentWindow?.postMessage(packet, '*');
      }
    }
  };

  registerIframe(uid: string, frame: HTMLIFrameElement | null): void {
    if (frame) {
      this.iframeRegistry.set(uid, frame);
      frame.contentWindow?.postMessage(
        { type: 'anemone:theme', theme: this.effectiveBaseTheme },
        '*'
      );
    } else {
      this.iframeRegistry.delete(uid);
    }
  }

  private themeAssetUrl(themeId: string, file?: string | null): string {
    if (!file || !this.serverUrl) return 'none';
    return `url("${this.serverUrl}/themes/${encodeURIComponent(themeId)}/${encodeURIComponent(file)}?_t=${this.themeCacheBust}")`;
  }

  private broadcastTheme(): void {
    const rootStyle = document.documentElement.style;
    const base = this.effectiveBaseTheme;
    const custom = this.activeCustomTheme;

    document.documentElement.dataset.theme = base;
    document.documentElement.toggleAttribute('data-custom-theme', !!custom);

    // Clear previously injected custom CSS tokens before applying active theme tokens
    for (const key of this.appliedTokenKeys) {
      rootStyle.removeProperty(key);
    }
    this.appliedTokenKeys.clear();

    if (custom) {
      rootStyle.setProperty('--theme-canvas-image', this.themeAssetUrl(custom.id, custom.assets.canvas));
      rootStyle.setProperty('--theme-sidebar-image', this.themeAssetUrl(custom.id, custom.assets.sidebar));
      rootStyle.setProperty(
        '--theme-sidebar-rail-image',
        this.themeAssetUrl(custom.id, custom.assets.sidebarRail)
      );
      rootStyle.setProperty('--theme-topbar-image', this.themeAssetUrl(custom.id, custom.assets.topbar));
      rootStyle.setProperty('--theme-image-rendering', custom.style === 'pixel' ? 'pixelated' : 'auto');

      if (custom.fit === 'tile') {
        rootStyle.setProperty('--theme-bg-size', 'auto');
        rootStyle.setProperty('--theme-bg-repeat', 'repeat');
        rootStyle.setProperty('--theme-bg-position', 'top left');
      } else if (custom.fit === 'stretch') {
        rootStyle.setProperty('--theme-bg-size', '100% 100%');
        rootStyle.setProperty('--theme-bg-repeat', 'no-repeat');
        rootStyle.setProperty('--theme-bg-position', 'center');
      } else {
        rootStyle.setProperty('--theme-bg-size', 'cover');
        rootStyle.setProperty('--theme-bg-repeat', 'no-repeat');
        rootStyle.setProperty('--theme-bg-position', 'center');
      }

      const tintRgb = base === 'light' ? '251, 248, 242' : '6, 16, 25';
      rootStyle.setProperty('--theme-bar-overlay', `rgba(${tintRgb}, ${custom.overlayOpacity})`);

      for (const [key, value] of Object.entries(custom.tokens ?? {})) {
        if (key.startsWith('--')) {
          rootStyle.setProperty(key, value);
          this.appliedTokenKeys.add(key);
        }
      }
    } else {
      rootStyle.setProperty('--theme-canvas-image', 'none');
      rootStyle.setProperty('--theme-sidebar-image', 'none');
      rootStyle.setProperty('--theme-sidebar-rail-image', 'none');
      rootStyle.setProperty('--theme-topbar-image', 'none');
      rootStyle.setProperty('--theme-image-rendering', 'auto');
      rootStyle.setProperty('--theme-bg-size', 'cover');
      rootStyle.setProperty('--theme-bg-repeat', 'no-repeat');
      rootStyle.setProperty('--theme-bg-position', 'center');
      rootStyle.setProperty('--theme-bar-overlay', 'transparent');
    }

    const gap = Math.max(0, Math.min(24, Number(this.config.windowGap ?? 6)));
    rootStyle.setProperty('--window-gap', `${gap}px`);

    for (const [key, value] of Object.entries(this.config.customTokens ?? {})) {
      if (key.startsWith('--')) {
        rootStyle.setProperty(key, value);
        this.appliedTokenKeys.add(key);
      }
    }

    for (const frame of this.iframeRegistry.values()) {
      frame.contentWindow?.postMessage({ type: 'anemone:theme', theme: base }, '*');
    }
  }

  applySnapshot(snap: WorkspaceSnapshot): void {
    this.rootPath = snap.rootPath;
    this.serverUrl = snap.serverUrl;
    this.config = { ...DEFAULT_CONFIG, ...snap.config };
    this.apps = snap.apps;
    this.pendingApps = snap.pendingApps;
    this.themes = snap.themes ?? [];
    this.themeCacheBust += 1;
    if (this.selectedTag && !this.allTags.includes(this.selectedTag)) {
      this.selectedTag = null;
    }
    this.broadcastTheme();
  }

  async rescan(): Promise<void> {
    try {
      const snap = await api.getWorkspaceSnapshot();
      this.applySnapshot(snap);
    } catch (err) {
      this.errorBanner = String(err);
    }
  }

  async updateConfig(patch: Partial<WorkspaceConfig>): Promise<void> {
    const next: WorkspaceConfig = { ...this.config, ...patch };
    this.config = next;
    this.broadcastTheme();
    try {
      const snap = await api.saveWorkspaceConfig(next);
      this.applySnapshot(snap);
    } catch (err) {
      this.errorBanner = String(err);
    }
  }

  selectThemeChoice(choice: string): void {
    if (choice === 'builtin:dark') {
      void this.updateConfig({ theme: 'dark', activeTheme: null });
    } else if (choice === 'builtin:light') {
      void this.updateConfig({ theme: 'light', activeTheme: null });
    } else if (choice.startsWith('custom:')) {
      const id = choice.slice('custom:'.length);
      const found = this.themes.find((t) => t.id === id);
      void this.updateConfig({
        activeTheme: id,
        theme: found ? found.base : this.config.theme,
      });
    }
  }

  toggleBarExpanded(): void {
    void this.updateConfig({ barExpanded: !this.config.barExpanded });
  }

  toggleTerminalDock(): void {
    if (this.terminalOpen) {
      this.terminalOpen = false;
      return;
    }
    if (this.terminalSessions.length === 0) {
      this.newTerminalSession();
    } else {
      this.terminalOpen = true;
    }
  }

  newTerminalSession(): void {
    const num = this.termCounter++;
    const id = `term-${num}-${Date.now()}`;
    const title = num === 1 ? 'Terminal' : `Terminal ${num}`;
    this.terminalSessions = [...this.terminalSessions, { id, title }];
    this.activeTerminalId = id;
    this.terminalOpen = true;
  }

  async closeTerminalSession(id: string): Promise<void> {
    try {
      await api.ptyKill(id);
    } catch {
      // Ignore if already exited
    }
    const idx = this.terminalSessions.findIndex((s) => s.id === id);
    const remaining = this.terminalSessions.filter((s) => s.id !== id);
    this.terminalSessions = remaining;
    if (remaining.length === 0) {
      this.activeTerminalId = null;
      this.terminalOpen = false;
    } else if (this.activeTerminalId === id) {
      const nextIdx = Math.min(idx, remaining.length - 1);
      this.activeTerminalId = remaining[Math.max(0, nextIdx)].id;
    }
  }

  setTerminalDock(terminalDock: TerminalDockPosition): void {
    void this.updateConfig({ terminalDock });
  }

  getAppById(appId?: string): RegisteredApp | undefined {
    if (!appId) return undefined;
    return this.apps.find((a) => a.manifest.id === appId);
  }

  getAppWindow(appId: string): WorkspaceWindow | undefined {
    return this.windows.find((w) => w.appId === appId);
  }

  getAppState(appId: string): AppState {
    const win = this.getAppWindow(appId);
    if (win) return win.background ? 'background' : 'active';
    return this.runningProcesses[appId] ? 'background' : 'idle';
  }

  async openApp(app: RegisteredApp): Promise<void> {
    const existing = this.getAppWindow(app.manifest.id);
    if (existing) {
      existing.background = false;
      this.focusWindow(existing.uid);
      return;
    }

    const uid = `app-${app.manifest.id}-${Date.now()}`;
    const isProcess = app.manifest.runtime === 'process';
    const hasWebPort = isProcess && !!app.manifest.port && app.manifest.mode !== 'console';

    const win: WorkspaceWindow = {
      uid,
      appId: app.manifest.id,
      folderName: app.folderName,
      title: app.manifest.name,
      mode: 'tiled',
      background: false,
      zIndex: ++this.nextZ,
      rect: this.defaultFloatingRect(),
      reloadKey: 0,
      showLogs: isProcess && !hasWebPort,
    };

    this.windows = [...this.windows, win];
    this.activeWindowUid = uid;
    this.syncGridRatios();

    if (isProcess && !this.runningProcesses[app.manifest.id]) {
      await this.startProcess(app.manifest.id);
    }
  }

  private defaultFloatingRect(): FloatingRect {
    const offset = (this.floatingWindows.length % 5) * 26;
    return {
      x: 48 + offset,
      y: 36 + offset,
      width: 640,
      height: 440,
    };
  }

  focusWindow(uid: string): void {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;
    win.zIndex = ++this.nextZ;
    this.activeWindowUid = uid;
  }

  toggleWindowMode(uid: string, bounds?: { width: number; height: number }): void {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;

    if (win.mode === 'tiled') {
      win.mode = 'floating';
      win.zIndex = ++this.nextZ;
      if (bounds) {
        const w = Math.min(Math.max(360, Math.round(bounds.width * 0.58)), bounds.width - 24);
        const h = Math.min(Math.max(240, Math.round(bounds.height * 0.65)), bounds.height - 24);
        const offset = ((this.floatingWindows.length - 1) % 5) * 24;
        win.rect = {
          x: Math.max(
            12,
            Math.min(bounds.width - w - 12, Math.round((bounds.width - w) / 2) + offset)
          ),
          y: Math.max(
            12,
            Math.min(bounds.height - h - 12, Math.round((bounds.height - h) / 2) + offset)
          ),
          width: w,
          height: h,
        };
      }
    } else {
      win.mode = 'tiled';
    }

    this.activeWindowUid = uid;
    this.syncGridRatios();
  }

  updateFloatingRect(uid: string, rect: FloatingRect): void {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;
    win.rect = rect;
  }

  swapTiledWindows(sourceUid: string, targetUid: string): void {
    if (sourceUid === targetUid) return;
    const srcIdx = this.windows.findIndex((w) => w.uid === sourceUid);
    const dstIdx = this.windows.findIndex((w) => w.uid === targetUid);
    if (srcIdx === -1 || dstIdx === -1) return;
    const next = [...this.windows];
    const tmp = next[srcIdx];
    next[srcIdx] = next[dstIdx];
    next[dstIdx] = tmp;
    this.windows = next;
  }

  sendToBackground(uid: string): void {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;
    const app = this.getAppById(win.appId);
    if (app && !app.manifest.allowBackground) return;
    win.background = true;
    this.syncGridRatios();
  }

  restoreFromBackground(uid: string): void {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;
    win.background = false;
    this.focusWindow(uid);
    this.syncGridRatios();
  }

  reloadWindow(uid: string): void {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;
    win.reloadKey += 1;
  }

  toggleWindowLogs(uid: string): void {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;
    win.showLogs = !win.showLogs;
  }

  async closeWindow(uid: string): Promise<void> {
    const win = this.windows.find((w) => w.uid === uid);
    if (!win) return;

    this.windows = this.windows.filter((w) => w.uid !== uid);
    this.iframeRegistry.delete(uid);
    if (this.activeWindowUid === uid) {
      this.activeWindowUid = this.windows.find((w) => !w.background)?.uid ?? null;
    }
    this.syncGridRatios();

    if (this.runningProcesses[win.appId]) {
      await this.stopProcess(win.appId);
    }
  }

  async startProcess(appId: string): Promise<void> {
    try {
      const status = await api.startAppProcess(appId);
      this.runningProcesses = { ...this.runningProcesses, [appId]: status };
    } catch (err) {
      this.errorBanner = String(err);
    }
  }

  async stopProcess(appId: string): Promise<void> {
    try {
      await api.stopAppProcess(appId);
      const next = { ...this.runningProcesses };
      delete next[appId];
      this.runningProcesses = next;
    } catch (err) {
      this.errorBanner = String(err);
    }
  }

  getGridDimensions(): { cols: number; rows: number } {
    const count = this.tiledWindows.length;
    if (count <= 1) return { cols: 1, rows: 1 };
    if (count === 2) return { cols: 2, rows: 1 };
    if (count <= 4) return { cols: 2, rows: 2 };
    const cols = Math.ceil(Math.sqrt(count));
    const rows = Math.ceil(count / cols);
    return { cols, rows };
  }

  syncGridRatios(): void {
    const { cols, rows } = this.getGridDimensions();
    if (this.colRatios.length !== cols) {
      this.colRatios = Array.from({ length: cols }, () => 100 / cols);
    }
    if (this.rowRatios.length !== rows) {
      this.rowRatios = Array.from({ length: rows }, () => 100 / rows);
    }
  }

  resetGridRatios(): void {
    const { cols, rows } = this.getGridDimensions();
    this.colRatios = Array.from({ length: cols }, () => 100 / cols);
    this.rowRatios = Array.from({ length: rows }, () => 100 / rows);
  }

  private uniqueSuggestedId(folderName: string): string {
    let base = folderName
      .toLowerCase()
      .replace(/[^a-z0-9_-]/g, '-')
      .replace(/^[-_]+/, '');
    if (!base || !/^[a-z0-9]/.test(base)) {
      base = `app-${base || 'custom'}`;
    }
    const usedIds = new Set(this.apps.map((a) => a.manifest.id));
    if (!usedIds.has(base)) return base;
    let suffix = 2;
    while (usedIds.has(`${base}-${suffix}`)) {
      suffix += 1;
    }
    return `${base}-${suffix}`;
  }

  openPendingReview(pending: PendingApp): void {
    const suggestedId = this.uniqueSuggestedId(pending.folderName);
    const manifest: AppManifest = pending.manifest
      ? {
          ...structuredClone($state.snapshot(pending.manifest)),
          id: suggestedId,
        }
      : {
          id: suggestedId,
          name: pending.folderName,
          version: '0.1.0',
          description: '',
          tags: [],
          runtime: pending.suggestedRuntime,
          entry:
            pending.suggestedEntry ?? (pending.suggestedRuntime === 'web' ? 'index.html' : null),
          command: pending.suggestedCommand ?? null,
          port: null,
          mode: pending.suggestedRuntime === 'process' ? 'console' : null,
          allowBackground: true,
          permissions: {
            folders: [{ path: `data/${pending.folderName}`, access: 'read-write' }],
          },
        };
    this.editingManifest = { folderName: pending.folderName, manifest, isNew: true };
  }

  openAppConfig(app: RegisteredApp): void {
    this.editingManifest = {
      folderName: app.folderName,
      manifest: structuredClone($state.snapshot(app.manifest)),
      isNew: false,
    };
  }

  async saveManifest(folderName: string, manifest: AppManifest): Promise<void> {
    try {
      const snap = await api.saveAppManifest(folderName, manifest);
      this.applySnapshot(snap);
      const win = this.getAppWindow(manifest.id);
      if (win) {
        win.title = manifest.name;
      }
      this.editingManifest = null;
    } catch (err) {
      this.errorBanner = String(err);
    }
  }

  async importFolder(): Promise<void> {
    try {
      const selected = await api.pickFolder();
      if (!selected) return;
      const result = await api.importAppFolder(selected);
      this.applySnapshot(result.snapshot);

      const pending = result.snapshot.pendingApps.find(
        (p) => p.folderName === result.folderName
      );
      if (pending) {
        this.openPendingReview(pending);
        return;
      }
      const registered = result.snapshot.apps.find((a) => a.folderName === result.folderName);
      if (registered) {
        this.openAppConfig(registered);
      }
    } catch (err) {
      this.errorBanner = String(err);
    }
  }

  async importFromGitHub(repoUrl: string, branch?: string): Promise<string> {
    const result = await api.importGitHubApp(repoUrl, branch);
    this.applySnapshot(result.snapshot);

    const pending = result.snapshot.pendingApps.find((p) => p.folderName === result.folderName);
    if (pending) {
      this.githubImportOpen = false;
      this.openPendingReview(pending);
    }
    return result.folderName;
  }

  async deleteAppFolder(folderName: string): Promise<void> {
    try {
      const toClose = this.windows.filter((w) => w.folderName === folderName);
      for (const win of toClose) {
        this.closeWindow(win.uid);
      }
      const snap = await api.deleteAppFolder(folderName);
      this.applySnapshot(snap);
      if (this.editingManifest?.folderName === folderName) {
        this.editingManifest = null;
      }
    } catch (err) {
      this.errorBanner = String(err);
    }
  }

  async createBlankApp(folderName: string, name: string, runtime: 'web' | 'process'): Promise<void> {
    try {
      const snap = await api.createBlankApp(folderName, name, runtime);
      this.applySnapshot(snap);
      this.createAppOpen = false;
    } catch (err) {
      this.errorBanner = String(err);
    }
  }
}

export const anemone = new AnemoneStore();
