import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import type {
  AppManifest,
  GitHubRepoBranches,
  ImportResult,
  ProcessStatus,
  WorkspaceConfig,
  WorkspaceSnapshot,
} from './types';

export const api = {
  getWorkspaceSnapshot: () => invoke<WorkspaceSnapshot>('get_workspace_snapshot'),

  saveWorkspaceConfig: (config: WorkspaceConfig) =>
    invoke<WorkspaceSnapshot>('save_workspace_config', { config }),

  saveAppManifest: (folderName: string, manifest: AppManifest) =>
    invoke<WorkspaceSnapshot>('save_app_manifest', { folderName, manifest }),

  importAppFolder: (sourcePath: string) =>
    invoke<ImportResult>('import_app_folder', { sourcePath }),

  listGitHubRepoBranches: (repoUrl: string) =>
    invoke<GitHubRepoBranches>('list_github_repo_branches', { repoUrl }),

  importGitHubApp: (repoUrl: string, branch?: string) =>
    invoke<ImportResult>('import_github_app', { repoUrl, branch: branch ?? null }),

  createBlankApp: (folderName: string, name: string, runtime: string) =>
    invoke<WorkspaceSnapshot>('create_blank_app', { folderName, name, runtime }),

  deleteAppFolder: (folderName: string) =>
    invoke<WorkspaceSnapshot>('delete_app_folder', { folderName }),

  openWorkspaceFolder: (relPath?: string) =>
    invoke<void>('open_workspace_folder', { relPath: relPath ?? null }),

  pickFolder: async (): Promise<string | null> => {
    const selected = await openDialog({ directory: true, multiple: false });
    return typeof selected === 'string' ? selected : null;
  },

  startAppProcess: (appId: string) =>
    invoke<ProcessStatus>('start_app_process', { appId }),

  stopAppProcess: (appId: string) =>
    invoke<void>('stop_app_process', { appId }),

  listRunningProcesses: () => invoke<ProcessStatus[]>('list_running_processes'),

  ptySpawn: (sessionId: string, cols: number, rows: number) =>
    invoke<void>('pty_spawn', { sessionId, cols, rows }),

  ptyWrite: (sessionId: string, data: string) =>
    invoke<void>('pty_write', { sessionId, data }),

  ptyResize: (sessionId: string, cols: number, rows: number) =>
    invoke<void>('pty_resize', { sessionId, cols, rows }),

  ptyKill: (sessionId: string) => invoke<void>('pty_kill', { sessionId }),

  onProcLog: (
    cb: (payload: { appId: string; stream: 'stdout' | 'stderr' | 'system'; line: string }) => void
  ): Promise<UnlistenFn> => listen('proc-log', (e) => cb(e.payload as never)),

  onProcExit: (
    cb: (payload: { appId: string; code: number | null }) => void
  ): Promise<UnlistenFn> => listen('proc-exit', (e) => cb(e.payload as never)),

  onPtyData: (
    cb: (payload: { sessionId: string; data: string }) => void
  ): Promise<UnlistenFn> => listen('pty-data', (e) => cb(e.payload as never)),

  onPtyExit: (
    cb: (payload: { sessionId: string }) => void
  ): Promise<UnlistenFn> => listen('pty-exit', (e) => cb(e.payload as never)),
};
