import { useEffect, useState } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  Layout,
  PageHeader,
  PageLoading,
} from "@/components/layout";
import {
  useProjectStore,
  formatDuration,
  selectIsExporting,
  selectExportProgress,
} from "@/services/project-store";
import * as bridge from "@/services/tauri-bridge";
import type { TemplateId, CameraStrength, ResolutionPreset, PreviewFrame } from "@/types";

export default function EditorPage() {
  const { projectId } = useParams<{ projectId: string }>();
  const navigate = useNavigate();

  const {
    currentProject,
    currentProjectLoading,
    loadProject,
    updateProjectSettings,
    startExport,
    cancelExport,
    exportStatus,
  } = useProjectStore();

  const isExporting = useProjectStore(selectIsExporting);
  const exportProgress = useProjectStore(selectExportProgress);

  const [selectedPreset, setSelectedPreset] =
    useState<ResolutionPreset>("1080p");

  const [previewFrame, setPreviewFrame] = useState<PreviewFrame | null>(null);
  const [previewLoading, setPreviewLoading] = useState(true);
  const [playheadMs, setPlayheadMs] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);

  useEffect(() => {
    if (projectId) {
      loadProject(projectId).catch(() => {
        navigate("/");
      });
      setPlayheadMs(0);
      setIsPlaying(false);
    }
  }, [projectId, loadProject, navigate]);

  const durationMs = Math.max(
    0,
    Math.floor((currentProject?.recording.duration_ns ?? 0) / 1_000_000)
  );

  // Fetch preview frame when playhead moves (debounced).
  useEffect(() => {
    if (!currentProject || !projectId) return;

    const handle = setTimeout(() => {
      setPreviewLoading(true);
      bridge
        .getPreviewFrame({
          project_id: projectId,
          time_ns: Math.max(0, playheadMs) * 1_000_000,
          width: 1280,
          height: 720,
        })
        .then((frame) => setPreviewFrame(frame))
        .catch((err) => console.error("Failed to load preview:", err))
        .finally(() => setPreviewLoading(false));
    }, isPlaying ? 0 : 150);

    return () => clearTimeout(handle);
  }, [currentProject, projectId, playheadMs, isPlaying]);

  // Simple preview playback (low FPS).
  useEffect(() => {
    if (!isPlaying) return;
    const interval = setInterval(() => {
      setPlayheadMs((ms) => {
        const next = ms + 250;
        if (next >= durationMs) {
          setIsPlaying(false);
          return durationMs;
        }
        return next;
      });
    }, 250);
    return () => clearInterval(interval);
  }, [isPlaying, durationMs]);

  const handleTemplateChange = (templateId: TemplateId) => {
    updateProjectSettings(undefined, { template_id: templateId });
  };

  const handleCameraStrengthChange = (strength: CameraStrength) => {
    updateProjectSettings(undefined, { camera_strength: strength });
  };

  const handleExport = async () => {
    await startExport(selectedPreset);
  };

  if (currentProjectLoading || !currentProject) {
    return (
      <Layout>
        <PageLoading />
      </Layout>
    );
  }

  return (
    <Layout showNav={false}>
      <div className="flex flex-col h-full">
        <PageHeader
          title={currentProject.recording.window_title}
          subtitle={`${currentProject.recording.app_name} - ${formatDuration(currentProject.recording.duration_ns)}`}
          actions={
            <button
              onClick={() => navigate("/")}
              className="rounded-lg border border-border px-4 py-2 text-sm font-medium transition-colors hover:bg-accent"
            >
              返回项目列表
            </button>
          }
        />

        <div className="flex flex-1 overflow-hidden">
          {/* Preview area */}
          <div className="flex-1 flex flex-col bg-muted/30">
            <div className="flex-1 flex items-center justify-center p-6">
              <div className="aspect-video w-full max-w-4xl rounded-lg bg-black overflow-hidden shadow-lg">
                {previewLoading ? (
                  <div className="flex h-full items-center justify-center">
                    <span className="text-white/50">预览加载中...</span>
                  </div>
                ) : previewFrame && previewFrame.data ? (
                  <img
                    src={`data:image/png;base64,${previewFrame.data}`}
                    alt="Preview"
                    className="w-full h-full object-contain"
                  />
                ) : (
                  <div className="flex h-full flex-col items-center justify-center gap-2">
                    <svg
                      className="w-12 h-12 text-white/30"
                      fill="none"
                      stroke="currentColor"
                      viewBox="0 0 24 24"
                    >
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth={1.5}
                        d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z"
                      />
                    </svg>
                    <span className="text-white/50 text-sm">暂无预览</span>
                    <span className="text-white/30 text-xs">录制功能开发中</span>
                  </div>
                )}
              </div>
            </div>

              {/* Timeline */}
              <div className="h-24 border-t border-border bg-card p-4">
                <div className="flex items-center gap-4">
                <button
                  onClick={() => setIsPlaying((v) => !v)}
                  className="p-2 rounded-full hover:bg-accent"
                  title={isPlaying ? "暂停" : "播放"}
                >
                  <svg
                    className="w-6 h-6"
                    fill="currentColor"
                    viewBox="0 0 24 24"
                  >
                    {isPlaying ? (
                      <path d="M6 5h4v14H6zm8 0h4v14h-4z" />
                    ) : (
                      <path d="M8 5v14l11-7z" />
                    )}
                  </svg>
                </button>
                <input
                  type="range"
                  min={0}
                  max={durationMs}
                  value={playheadMs}
                  onChange={(e) => {
                    setIsPlaying(false);
                    setPlayheadMs(Number(e.target.value));
                  }}
                  className="flex-1"
                />
                <span className="text-sm text-muted-foreground">
                  {formatDuration(playheadMs * 1_000_000)} /{" "}
                  {formatDuration(currentProject.recording.duration_ns)}
                </span>
                </div>
              </div>
          </div>

          {/* Settings sidebar */}
          <aside className="w-80 border-l border-border bg-card flex flex-col">
            <div className="p-4 border-b border-border">
              <h2 className="text-lg font-semibold">导出设置</h2>
            </div>

            <div className="flex-1 overflow-auto p-4 space-y-6">
              {/* Template */}
              <div>
                <label className="text-sm font-medium">模板</label>
                <div className="mt-2 grid grid-cols-3 gap-2">
                  {(
                    [
                      { id: "clean_light", label: "明亮" },
                      { id: "dark_studio", label: "暗黑" },
                      { id: "blur_backdrop", label: "模糊" },
                    ] as const
                  ).map((template) => (
                    <button
                      key={template.id}
                      onClick={() => handleTemplateChange(template.id)}
                      className={`p-3 rounded-lg border-2 text-xs transition-all ${
                        currentProject.render.template_id === template.id
                          ? "border-primary bg-primary/10"
                          : "border-border hover:border-primary/50"
                      }`}
                    >
                      {template.label}
                    </button>
                  ))}
                </div>
              </div>

              {/* Camera strength */}
              <div>
                <label className="text-sm font-medium">镜头跟随强度</label>
                <div className="mt-2 grid grid-cols-3 gap-2">
                  {(
                    [
                      { id: "soft", label: "柔和" },
                      { id: "balanced", label: "平衡" },
                      { id: "strong", label: "强烈" },
                    ] as const
                  ).map((strength) => (
                    <button
                      key={strength.id}
                      onClick={() => handleCameraStrengthChange(strength.id)}
                      className={`p-3 rounded-lg border-2 text-xs transition-all ${
                        currentProject.render.camera_strength === strength.id
                          ? "border-primary bg-primary/10"
                          : "border-border hover:border-primary/50"
                      }`}
                    >
                      {strength.label}
                    </button>
                  ))}
                </div>
              </div>

              {/* Click effects */}
              <div>
                <label className="flex items-center gap-2 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={currentProject.render.click_effect}
                    onChange={(e) =>
                      updateProjectSettings(undefined, {
                        click_effect: e.target.checked,
                      })
                    }
                    className="rounded border-border"
                  />
                  <span className="text-sm">点击波纹效果</span>
                </label>
              </div>

              {/* Resolution */}
              <div>
                <label className="text-sm font-medium">导出分辨率</label>
                <select
                  value={selectedPreset}
                  onChange={(e) =>
                    setSelectedPreset(e.target.value as ResolutionPreset)
                  }
                  className="mt-2 w-full rounded-lg border border-border bg-background p-2 text-sm"
                >
                  <option value="720p">720p (1280x720)</option>
                  <option value="1080p">1080p (1920x1080)</option>
                  <option value="original">原始分辨率</option>
                </select>
              </div>
            </div>

            {/* Export button */}
            <div className="p-4 border-t border-border">
              {isExporting ? (
                <div className="space-y-2">
                  <div className="flex items-center justify-between text-sm">
                    <span>导出中...</span>
                    <span>{Math.round(exportProgress * 100)}%</span>
                  </div>
                  <div className="h-2 bg-muted rounded-full overflow-hidden">
                    <div
                      className="h-full bg-primary transition-all"
                      style={{ width: `${exportProgress * 100}%` }}
                    />
                  </div>
                  <button
                    onClick={cancelExport}
                    className="w-full rounded-lg border border-border py-2 text-sm font-medium hover:bg-accent"
                  >
                    取消导出
                  </button>
                </div>
              ) : exportStatus.status === "completed" ? (
                <div className="space-y-2">
                  <div className="p-3 rounded-lg bg-green-500/10 text-green-600 text-sm">
                    导出完成
                  </div>
                  <button
                    onClick={handleExport}
                    className="w-full rounded-lg bg-primary py-2 text-primary-foreground font-medium"
                  >
                    重新导出
                  </button>
                </div>
              ) : (
                <button
                  onClick={handleExport}
                  className="w-full rounded-lg bg-primary py-2 text-primary-foreground font-medium transition-colors hover:bg-primary/90"
                >
                  导出视频
                </button>
              )}
            </div>
          </aside>
        </div>
      </div>
    </Layout>
  );
}
