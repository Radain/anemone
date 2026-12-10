export type ThemeMode = 'dark' | 'light';
export type TerminalDockPosition = 'bottom' | 'right';
export type AppRuntime = 'web' | 'process';
export type FolderAccess = 'read' | 'read-write';
export type WindowMode = 'tiled' | 'floating';
export type AppState = 'active' | 'background' | 'idle';
export type PendingReason = 'missing-manifest' | 'invalid-manifest' | 'duplicate-id';

export interface WorkspaceConfig {
  theme: ThemeMode;
  activeTheme?: string | null;
  barExpanded: boolean;
  language: string;
  terminalDock: TerminalDockPosition;
  terminalHeight: number;
  terminalWidth: number;
  windowGap: number;
  customTokens: Record<string, string>;
}

export interface ThemeAssets {
  canvas?: string | null;
  sidebar?: string | null;
  sidebarRail?: string | null;
  topbar?: string | null;
}

export interface CustomTheme {
  id: string;
  name: string;
  base: ThemeMode;
  style: 'hd' | 'pixel';
  fit: 'cover' | 'tile' | 'stretch';
  overlayOpacity: number;
  tokens: Record<string, string>;
  assets: ThemeAssets;
}

export interface FolderPermission {
  path: string;
  access: FolderAccess;
}

export interface AppPermissions {
  folders: FolderPermission[];
}

export interface AppManifest {
  id: string;
  name: string;
  version: string;
  description: string;
  tags: string[];
  runtime: AppRuntime;
  entry?: string | null;
  command?: string | null;
  port?: number | null;
  mode?: 'web' | 'console' | null;
  allowBackground: boolean;
  permissions: AppPermissions;
}

export interface RegisteredApp {
  folderName: string;
  manifest: AppManifest;
}

export interface PendingApp {
  folderName: string;
  reason: PendingReason;
  manifest?: AppManifest | null;
  suggestedRuntime: AppRuntime;
  suggestedEntry?: string | null;
  suggestedCommand?: string | null;
}

export interface WorkspaceSnapshot {
  rootPath: string;
  serverUrl: string;
  config: WorkspaceConfig;
  apps: RegisteredApp[];
  pendingApps: PendingApp[];
  themes: CustomTheme[];
}

export interface ImportResult {
  snapshot: WorkspaceSnapshot;
  folderName: string;
}

export interface GitHubBranchInfo {
  name: string;
  sha: string;
  isDefault: boolean;
}

export interface GitHubRepoBranches {
  owner: string;
  repo: string;
  requestedBranch?: string | null;
  branches: GitHubBranchInfo[];
}

export interface ProcessStatus {
  appId: string;
  pid: number;
  running: boolean;
  port?: number | null;
}

export interface ProcLogLine {
  stream: 'stdout' | 'stderr' | 'system';
  line: string;
  ts: number;
}

export interface FloatingRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface WorkspaceWindow {
  uid: string;
  appId: string;
  folderName: string;
  title: string;
  mode: WindowMode;
  background: boolean;
  zIndex: number;
  rect: FloatingRect;
  reloadKey: number;
  showLogs: boolean;
}

export interface TerminalSession {
  id: string;
  title: string;
}
