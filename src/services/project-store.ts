/**
 * Zustand Project Store
 *
 * Central state management for projects, recording status, and navigation.
 */

import { create } from "zustand";
import { subscribeWithSelector } from "zustand/middleware";
import type {
  Project,
  ProjectSummary,
  RecordingStatus,
  WindowInfo,
  AudioConfig,
  RenderSettings,
  EditSettings,
  ExportStatus,
} from "@/types";
import { DEFAULT_AUDIO_CONFIG } from "@/types";
import * as bridge from "@/services/tauri-bridge";

// ============================================================================
// State Types
// ============================================================================

export interface ProjectState {
  // Project list
  projects: ProjectSummary[];
  projectsLoading: boolean;

  // Current project
  currentProject: Project | null;
  currentProjectLoading: boolean;

  // Recording state
  recordingStatus: RecordingStatus;
  selectedWindow: WindowInfo | null;
  audioConfig: AudioConfig;

  // Available windows for selection
  availableWindows: WindowInfo[];
  windowsLoading: boolean;

  // Export state
  exportStatus: ExportStatus;
  currentExportId: string | null;

  // Navigation
  pendingNavigation: string | null;
}

export interface ProjectActions {
  // Project list actions
  loadProjects: () => Promise<void>;
  deleteProject: (projectId: string) => Promise<number>;
  openProjectFolder: (projectId: string) => Promise<void>;

  // Current project actions
  loadProject: (projectId: string) => Promise<void>;
  clearCurrentProject: () => void;
  updateProjectSettings: (
    edit?: Partial<EditSettings>,
    render?: Partial<RenderSettings>
  ) => Promise<void>;

  // Window selection
  loadWindows: () => Promise<void>;
  selectWindow: (window: WindowInfo | null) => void;

  // Audio config
  setAudioConfig: (config: Partial<AudioConfig>) => void;

  // Recording actions
  startRecording: () => Promise<string | null>;
  stopRecording: () => Promise<void>;
  pauseRecording: () => Promise<void>;
  resumeRecording: () => Promise<void>;
  updateRecordingStatus: (status: RecordingStatus) => void;

  // Export actions
  startExport: (
    preset: "720p" | "1080p" | "original",
    outputPath?: string
  ) => Promise<string | null>;
  cancelExport: () => Promise<void>;
  updateExportStatus: (status: ExportStatus) => void;

  // Navigation
  navigateTo: (path: string) => void;
  clearPendingNavigation: () => void;
}

export type ProjectStore = ProjectState & ProjectActions;

// ============================================================================
// Store Implementation
// ============================================================================

export const useProjectStore = create<ProjectStore>()(
  subscribeWithSelector((set, get) => ({
    // Initial state
    projects: [],
    projectsLoading: false,
    currentProject: null,
    currentProjectLoading: false,
    recordingStatus: { status: "idle" },
    selectedWindow: null,
    audioConfig: DEFAULT_AUDIO_CONFIG,
    availableWindows: [],
    windowsLoading: false,
    exportStatus: { status: "idle" },
    currentExportId: null,
    pendingNavigation: null,

    // Project list actions
    loadProjects: async () => {
      set({ projectsLoading: true });
      try {
        const projects = await bridge.listProjects();
        // Sort by updated_at descending (most recent first)
        projects.sort(
          (a, b) =>
            new Date(b.updated_at).getTime() - new Date(a.updated_at).getTime()
        );
        set({ projects, projectsLoading: false });
      } catch (error) {
        console.error("Failed to load projects:", error);
        set({ projectsLoading: false });
      }
    },

    deleteProject: async (projectId: string) => {
      const freedBytes = await bridge.deleteProject(projectId);
      // Refresh project list
      await get().loadProjects();
      return freedBytes;
    },

    openProjectFolder: async (projectId: string) => {
      await bridge.openProjectFolder(projectId);
    },

    // Current project actions
    loadProject: async (projectId: string) => {
      set({ currentProjectLoading: true });
      try {
        const project = await bridge.openProject(projectId);
        set({ currentProject: project, currentProjectLoading: false });
      } catch (error) {
        console.error("Failed to load project:", error);
        set({ currentProject: null, currentProjectLoading: false });
        throw error;
      }
    },

    clearCurrentProject: () => {
      set({ currentProject: null });
    },

    updateProjectSettings: async (
      edit?: Partial<EditSettings>,
      render?: Partial<RenderSettings>
    ) => {
      const { currentProject } = get();
      if (!currentProject) return;

      const newEdit = edit
        ? { ...currentProject.edit, ...edit }
        : currentProject.edit;
      const newRender = render
        ? { ...currentProject.render, ...render }
        : currentProject.render;

      await bridge.saveProjectSettings({
        project_id: currentProject.project_id,
        edit: edit ? newEdit : undefined,
        render: render ? newRender : undefined,
      });

      // Update local state
      set({
        currentProject: {
          ...currentProject,
          edit: newEdit,
          render: newRender,
        },
      });
    },

    // Window selection
    loadWindows: async () => {
      set({ windowsLoading: true });
      try {
        const windows = await bridge.listWindows();
        set({ availableWindows: windows, windowsLoading: false });
      } catch (error) {
        console.error("Failed to load windows:", error);
        set({ windowsLoading: false });
      }
    },

    selectWindow: (window: WindowInfo | null) => {
      set({ selectedWindow: window });
    },

    // Audio config
    setAudioConfig: (config: Partial<AudioConfig>) => {
      set((state) => ({
        audioConfig: { ...state.audioConfig, ...config },
      }));
    },

    // Recording actions
    startRecording: async () => {
      const { selectedWindow, audioConfig } = get();
      if (!selectedWindow) {
        console.error("No window selected");
        return null;
      }

      try {
        const result = await bridge.startRecording({
          window_id: selectedWindow.id,
          audio: audioConfig,
        });

        set({
          recordingStatus: {
            status: "recording",
            project_id: result.project_id,
            start_time_ns: result.start_time_ns,
            elapsed_ns: 0,
            is_paused: false,
          },
        });

        return result.project_id;
      } catch (error) {
        console.error("Failed to start recording:", error);
        return null;
      }
    },

    stopRecording: async () => {
      try {
        const result = await bridge.stopRecording();
        set({ recordingStatus: { status: "idle" } });

        // Navigate to editor with the new project (only if valid project_id)
        if (result.project_id && result.project_id.length > 0) {
          get().navigateTo(`/editor/${result.project_id}`);
        } else {
          console.error("No project_id returned from stopRecording");
          // Navigate back to home
          get().navigateTo("/");
        }
      } catch (error) {
        console.error("Failed to stop recording:", error);
        set({ recordingStatus: { status: "idle" } });
        // Navigate back to home on error
        get().navigateTo("/");
      }
    },

    pauseRecording: async () => {
      try {
        await bridge.pauseRecording();
        set((state) => {
          if (state.recordingStatus.status === "recording") {
            return {
              recordingStatus: {
                ...state.recordingStatus,
                is_paused: true,
              },
            };
          }
          return state;
        });
      } catch (error) {
        console.error("Failed to pause recording:", error);
      }
    },

    resumeRecording: async () => {
      try {
        await bridge.resumeRecording();
        set((state) => {
          if (state.recordingStatus.status === "recording") {
            return {
              recordingStatus: {
                ...state.recordingStatus,
                is_paused: false,
              },
            };
          }
          return state;
        });
      } catch (error) {
        console.error("Failed to resume recording:", error);
      }
    },

    updateRecordingStatus: (status: RecordingStatus) => {
      set({ recordingStatus: status });
    },

    // Export actions
    startExport: async (
      preset: "720p" | "1080p" | "original",
      outputPath?: string
    ) => {
      const { currentProject } = get();
      if (!currentProject) {
        console.error("No project loaded");
        return null;
      }

      try {
        const result = await bridge.startExport({
          project_id: currentProject.project_id,
          preset,
          output_path: outputPath ?? null,
        });

        set({
          currentExportId: result.export_id,
          exportStatus: {
            status: "exporting",
            progress: 0,
            eta_seconds: result.estimated_duration_seconds,
          },
        });

        return result.export_id;
      } catch (error) {
        console.error("Failed to start export:", error);
        return null;
      }
    },

    cancelExport: async () => {
      const { currentExportId } = get();
      if (!currentExportId) return;

      try {
        await bridge.cancelExport(currentExportId);
        set({
          exportStatus: { status: "cancelled" },
          currentExportId: null,
        });
      } catch (error) {
        console.error("Failed to cancel export:", error);
      }
    },

    updateExportStatus: (status: ExportStatus) => {
      set({ exportStatus: status });
      if (status.status === "completed" || status.status === "error") {
        set({ currentExportId: null });
      }
    },

    // Navigation
    navigateTo: (path: string) => {
      set({ pendingNavigation: path });
    },

    clearPendingNavigation: () => {
      set({ pendingNavigation: null });
    },
  }))
);

// ============================================================================
// Selectors
// ============================================================================

export const selectIsRecording = (state: ProjectStore) =>
  state.recordingStatus.status === "recording";

export const selectIsPaused = (state: ProjectStore) =>
  state.recordingStatus.status === "recording" &&
  state.recordingStatus.is_paused;

export const selectIsExporting = (state: ProjectStore) =>
  state.exportStatus.status === "exporting";

export const selectElapsedTime = (state: ProjectStore) => {
  if (state.recordingStatus.status === "recording") {
    return state.recordingStatus.elapsed_ns;
  }
  return 0;
};

export const selectExportProgress = (state: ProjectStore) => {
  if (state.exportStatus.status === "exporting") {
    return state.exportStatus.progress;
  }
  return 0;
};

// ============================================================================
// Utility Hooks
// ============================================================================

/**
 * Format nanoseconds to HH:MM:SS
 */
export function formatDuration(ns: number): string {
  const totalSeconds = Math.floor(ns / 1_000_000_000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;

  if (hours > 0) {
    return `${hours.toString().padStart(2, "0")}:${minutes.toString().padStart(2, "0")}:${seconds.toString().padStart(2, "0")}`;
  }
  return `${minutes.toString().padStart(2, "0")}:${seconds.toString().padStart(2, "0")}`;
}

/**
 * Format bytes to human-readable size
 */
export function formatFileSize(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.floor(Math.log(bytes) / Math.log(1024));
  const size = bytes / Math.pow(1024, i);
  return `${size.toFixed(i > 0 ? 1 : 0)} ${units[i]}`;
}
