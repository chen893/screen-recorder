import { useEffect } from "react";
import { BrowserRouter, Routes, Route } from "react-router-dom";
import HomePage from "./pages/home";
import SetupPage from "./pages/setup";
import EditorPage from "./pages/editor";
import SettingsPage from "./pages/settings";
import { useProjectStore } from "@/services/project-store";
import * as bridge from "@/services/tauri-bridge";

function App() {
  useEffect(() => {
    let unlistenTick: (() => void) | undefined;
    let unlistenExportProgress: (() => void) | undefined;
    let unlistenExportCompleted: (() => void) | undefined;
    let unlistenExportError: (() => void) | undefined;

    bridge
      .onRecordingTick((payload) => {
        useProjectStore.setState((state) => {
          if (state.recordingStatus.status !== "recording") return state;
          if (state.recordingStatus.project_id !== payload.project_id) return state;
          return {
            ...state,
            recordingStatus: {
              ...state.recordingStatus,
              elapsed_ns: payload.elapsed_ns,
            },
          };
        });
      })
      .then((u) => {
        unlistenTick = u;
      })
      .catch(() => {});

    bridge
      .onExportProgress((payload) => {
        const { currentExportId, updateExportStatus } = useProjectStore.getState();
        if (!currentExportId || currentExportId !== payload.export_id) return;
        updateExportStatus({
          status: "exporting",
          progress: payload.progress,
          eta_seconds: payload.eta_seconds,
        });
      })
      .then((u) => {
        unlistenExportProgress = u;
      })
      .catch(() => {});

    bridge
      .onExportCompleted((payload) => {
        const { currentExportId, updateExportStatus } = useProjectStore.getState();
        if (!currentExportId || currentExportId !== payload.export_id) return;
        updateExportStatus({ status: "completed", output_path: payload.output_path });
      })
      .then((u) => {
        unlistenExportCompleted = u;
      })
      .catch(() => {});

    bridge
      .onExportError((payload) => {
        const { currentExportId, updateExportStatus } = useProjectStore.getState();
        if (!currentExportId || currentExportId !== payload.export_id) return;
        updateExportStatus({ status: "error", message: payload.error });
      })
      .then((u) => {
        unlistenExportError = u;
      })
      .catch(() => {});

    return () => {
      unlistenTick?.();
      unlistenExportProgress?.();
      unlistenExportCompleted?.();
      unlistenExportError?.();
    };
  }, []);

  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<HomePage />} />
        <Route path="/setup" element={<SetupPage />} />
        <Route path="/editor/:projectId" element={<EditorPage />} />
        <Route path="/settings" element={<SettingsPage />} />
      </Routes>
    </BrowserRouter>
  );
}

export default App;
