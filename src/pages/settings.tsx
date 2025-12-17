import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Layout,
  PageHeader,
  PageContent,
  PageLoading,
} from "@/components/layout";
import * as bridge from "@/services/tauri-bridge";
import type { AppSettings } from "@/types";

export default function SettingsPage() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      setLoading(true);
      const s = await bridge.getSettings();
      setSettings(s);
      setError(null);
    } catch (e) {
      setError(bridge.handleIpcError(e));
    } finally {
      setLoading(false);
    }
  };

  const handleSelectOutputPath = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "选择默认导出路径",
        defaultPath: settings?.default_output_path,
      });
      if (selected && typeof selected === "string") {
        await updateSetting("default_output_path", selected);
      }
    } catch (e) {
      setError(bridge.handleIpcError(e));
    }
  };

  const updateSetting = async (
    key: keyof AppSettings,
    value: string
  ) => {
    if (!settings) return;
    try {
      setSaving(true);
      await bridge.updateSettings({ [key]: value });
      setSettings({ ...settings, [key]: value });
      setError(null);
    } catch (e) {
      setError(bridge.handleIpcError(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Layout>
      <div className="flex flex-col h-full">
        <PageHeader title="设置" />

        <PageContent className="flex-1 overflow-auto">
          {loading ? (
            <PageLoading />
          ) : (
            <div className="max-w-2xl space-y-6">
              {error && (
                <div className="rounded-lg bg-red-500/10 border border-red-500/20 p-4 text-sm text-red-500">
                  {error}
                </div>
              )}

              <section className="space-y-4">
                <h3 className="text-lg font-medium">存储路径</h3>

                <div className="rounded-lg border border-border bg-card p-4 space-y-4">
                  <div>
                    <label className="block text-sm font-medium text-foreground mb-1">
                      默认导出路径
                    </label>
                    <p className="text-xs text-muted-foreground mb-2">
                      视频导出时的默认保存位置
                    </p>
                    <div className="flex items-center gap-2">
                      <input
                        type="text"
                        readOnly
                        value={settings?.default_output_path || ""}
                        className="flex-1 rounded-md border border-input bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:ring-2 focus:ring-ring"
                        placeholder="选择导出路径..."
                      />
                      <button
                        onClick={handleSelectOutputPath}
                        disabled={saving}
                        className="rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90 disabled:opacity-50"
                      >
                        {saving ? "保存中..." : "浏览"}
                      </button>
                    </div>
                  </div>

                  <div>
                    <label className="block text-sm font-medium text-foreground mb-1">
                      项目存储路径
                    </label>
                    <p className="text-xs text-muted-foreground mb-2">
                      录制项目的存储位置
                    </p>
                    <div className="flex items-center gap-2">
                      <input
                        type="text"
                        readOnly
                        value={settings?.projects_path || ""}
                        className="flex-1 rounded-md border border-input bg-background px-3 py-2 text-sm text-muted-foreground"
                        disabled
                      />
                      <span className="text-xs text-muted-foreground">
                        (暂不支持修改)
                      </span>
                    </div>
                  </div>
                </div>
              </section>

              <section className="space-y-4">
                <h3 className="text-lg font-medium">快捷键</h3>

                <div className="rounded-lg border border-border bg-card p-4">
                  <div>
                    <label className="block text-sm font-medium text-foreground mb-1">
                      开始/停止录制
                    </label>
                    <p className="text-xs text-muted-foreground mb-2">
                      全局快捷键，用于快速开始或停止录制
                    </p>
                    <div className="flex items-center gap-2">
                      <input
                        type="text"
                        readOnly
                        value={settings?.shortcuts?.start_stop || ""}
                        className="w-40 rounded-md border border-input bg-background px-3 py-2 text-sm text-muted-foreground"
                        disabled
                      />
                      <span className="text-xs text-muted-foreground">
                        (暂不支持修改)
                      </span>
                    </div>
                  </div>
                </div>
              </section>
            </div>
          )}
        </PageContent>
      </div>
    </Layout>
  );
}
