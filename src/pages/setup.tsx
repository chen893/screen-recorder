import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import {
  Layout,
  PageHeader,
  PageContent,
  PageLoading,
  EmptyState,
} from "@/components/layout";
import { useProjectStore, selectIsRecording, formatDuration } from "@/services/project-store";
import type { WindowInfo } from "@/types";
import { cn } from "@/lib/utils";

export default function SetupPage() {
  const navigate = useNavigate();
  const {
    availableWindows,
    windowsLoading,
    selectedWindow,
    audioConfig,
    recordingStatus,
    loadWindows,
    selectWindow,
    setAudioConfig,
    startRecording,
    stopRecording,
    pauseRecording,
    resumeRecording,
  } = useProjectStore();

  const isRecording = useProjectStore(selectIsRecording);
  const [searchQuery, setSearchQuery] = useState("");
  const [isStarting, setIsStarting] = useState(false);

  useEffect(() => {
    loadWindows();
  }, [loadWindows]);

  const elapsedDisplay =
    recordingStatus.status === "recording"
      ? formatDuration(recordingStatus.elapsed_ns)
      : "00:00";

  const filteredWindows = availableWindows.filter(
    (w) =>
      w.title.toLowerCase().includes(searchQuery.toLowerCase()) ||
      w.app_name.toLowerCase().includes(searchQuery.toLowerCase())
  );

  const handleStartRecording = async () => {
    if (!selectedWindow || isStarting) return;
    setIsStarting(true);
    try {
      const projectId = await startRecording();
      if (projectId) {
        // Recording started successfully
        console.log("Recording started:", projectId);
      }
    } catch (error) {
      console.error("Failed to start recording:", error);
      alert("录制启动失败: " + String(error));
    } finally {
      setIsStarting(false);
    }
  };

  const handleStopRecording = async () => {
    try {
      await stopRecording();
      // stopRecording will navigate to editor automatically
    } catch (error) {
      console.error("Failed to stop recording:", error);
    }
  };

  const handleTogglePause = async () => {
    if (recordingStatus.status !== "recording") return;
    if (recordingStatus.is_paused) {
      await resumeRecording();
    } else {
      await pauseRecording();
    }
  };

  return (
    <Layout>
      <div className="flex flex-col h-full">
        <PageHeader
          title={isRecording ? "录制中" : "选择录制窗口"}
          subtitle={isRecording ? `${selectedWindow?.title} - ${elapsedDisplay}` : "选择要录制的应用程序窗口"}
          actions={
            <div className="flex items-center gap-2">
              {!isRecording && (
                <button
                  onClick={() => navigate("/")}
                  className="rounded-lg border border-border px-4 py-2 text-sm font-medium transition-colors hover:bg-accent"
                >
                  取消
                </button>
              )}
              {isRecording ? (
                <>
                  <button
                    onClick={handleTogglePause}
                    className="flex items-center gap-2 rounded-lg border border-border px-4 py-2 text-sm font-medium transition-colors hover:bg-accent"
                  >
                    {recordingStatus.status === "recording" &&
                    recordingStatus.is_paused ? (
                      <>
                        <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
                          <path d="M8 5v14l11-7z" />
                        </svg>
                        继续
                      </>
                    ) : (
                      <>
                        <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
                          <path d="M6 5h4v14H6zm8 0h4v14h-4z" />
                        </svg>
                        暂停
                      </>
                    )}
                  </button>
                  <button
                    onClick={handleStopRecording}
                    className="flex items-center gap-2 rounded-lg bg-gray-700 px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-gray-800"
                  >
                    <svg
                      className="w-4 h-4"
                      fill="currentColor"
                      viewBox="0 0 24 24"
                    >
                      <rect x="6" y="6" width="12" height="12" />
                    </svg>
                    停止录制
                  </button>
                </>
              ) : (
                <button
                  onClick={handleStartRecording}
                  disabled={!selectedWindow || isStarting}
                  className="flex items-center gap-2 rounded-lg bg-red-500 px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-red-600 disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  {isStarting ? (
                    <>
                      <svg className="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
                        <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
                        <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z" />
                      </svg>
                      启动中...
                    </>
                  ) : (
                    <>
                      <svg
                        className="w-4 h-4"
                        fill="currentColor"
                        viewBox="0 0 24 24"
                      >
                        <circle cx="12" cy="12" r="8" />
                      </svg>
                      开始录制
                    </>
                  )}
                </button>
              )}
            </div>
          }
        />

        <PageContent className="flex-1 overflow-hidden flex flex-col">
          {/* Search bar */}
          <div className="mb-4">
            <div className="relative">
              <svg
                className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-muted-foreground"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                />
              </svg>
              <input
                type="text"
                placeholder="搜索窗口..."
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                className="w-full rounded-lg border border-border bg-background pl-10 pr-4 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
              />
              <button
                onClick={() => loadWindows()}
                className="absolute right-2 top-1/2 -translate-y-1/2 p-1 rounded text-muted-foreground hover:text-foreground"
                title="刷新窗口列表"
              >
                <svg
                  className="w-4 h-4"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                  />
                </svg>
              </button>
            </div>
          </div>

          {/* Window list */}
          <div className="flex-1 overflow-auto">
            {windowsLoading ? (
              <PageLoading />
            ) : filteredWindows.length === 0 ? (
              <EmptyState
                icon={
                  <svg
                    className="w-16 h-16"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth={1.5}
                      d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z"
                    />
                  </svg>
                }
                title="未找到可录制的窗口"
                description="请打开要录制的应用程序，然后点击刷新"
                action={
                  <button
                    onClick={() => loadWindows()}
                    className="rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground"
                  >
                    刷新
                  </button>
                }
              />
            ) : (
              <div className="grid grid-cols-2 gap-4 lg:grid-cols-3">
                {filteredWindows.map((window) => (
                  <WindowCard
                    key={window.id}
                    window={window}
                    isSelected={selectedWindow?.id === window.id}
                    onClick={() => selectWindow(window)}
                  />
                ))}
              </div>
            )}
          </div>

          {/* Audio settings */}
          <div className="mt-4 pt-4 border-t border-border">
            <h3 className="text-sm font-medium mb-3">音频设置</h3>
            <div className="flex gap-4">
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={audioConfig.microphone}
                  onChange={(e) =>
                    setAudioConfig({ microphone: e.target.checked })
                  }
                  className="rounded border-border"
                />
                <span className="text-sm">麦克风</span>
              </label>
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={audioConfig.system_audio}
                  onChange={(e) =>
                    setAudioConfig({ system_audio: e.target.checked })
                  }
                  className="rounded border-border"
                />
                <span className="text-sm">系统声音</span>
              </label>
            </div>
          </div>
        </PageContent>
      </div>
    </Layout>
  );
}

interface WindowCardProps {
  window: WindowInfo;
  isSelected: boolean;
  onClick: () => void;
}

function WindowCard({ window, isSelected, onClick }: WindowCardProps) {
  return (
    <div
      onClick={onClick}
      className={cn(
        "relative rounded-lg border-2 overflow-hidden cursor-pointer transition-all",
        isSelected
          ? "border-primary ring-2 ring-primary/20"
          : "border-border hover:border-primary/50"
      )}
    >
      {/* Thumbnail */}
      <div className="aspect-video bg-muted flex items-center justify-center">
        {window.thumbnail ? (
          <img
            src={`data:image/png;base64,${window.thumbnail}`}
            alt={window.title}
            className="w-full h-full object-cover"
          />
        ) : (
          <svg
            className="w-12 h-12 text-muted-foreground"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={1.5}
              d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z"
            />
          </svg>
        )}
      </div>

      {/* Info */}
      <div className="p-3">
        <h3 className="font-medium text-sm truncate" title={window.title}>
          {window.title}
        </h3>
        <p className="text-xs text-muted-foreground truncate">
          {window.app_name}
        </p>
        <p className="text-xs text-muted-foreground mt-1">
          {window.width} x {window.height}
        </p>
      </div>

      {/* Selected indicator */}
      {isSelected && (
        <div className="absolute top-2 right-2 rounded-full bg-primary p-1">
          <svg
            className="w-4 h-4 text-primary-foreground"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={3}
              d="M5 13l4 4L19 7"
            />
          </svg>
        </div>
      )}
    </div>
  );
}
