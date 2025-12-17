# Tauri IPC 接口契约

**分支**: `001-auto-camera-recorder` | **日期**: 2025-12-17

本文档定义了前端与 Rust 后端之间的 IPC 接口契约。

---

## 概述

Tauri 使用命令（Commands）模式进行 IPC 通信。前端通过 `@tauri-apps/api` 调用后端命令，后端返回 JSON 序列化的响应。

### 通用响应格式

所有命令返回 `Result<T, E>` 类型，错误通过 Tauri 的错误处理机制传递。

```typescript
// 前端调用示例
import { invoke } from '@tauri-apps/api/core';

const result = await invoke<WindowInfo[]>('list_windows');
```

---

## 命令分类

### 1. 窗口管理 (Window)

#### `list_windows`

列出所有可录制的窗口。

**参数**: 无

**返回**:
```typescript
interface WindowInfo {
  id: string;              // 平台特定窗口标识符
  title: string;           // 窗口标题
  app_name: string;        // 应用名称
  app_icon?: string;       // Base64 编码的应用图标
  thumbnail?: string;      // Base64 编码的窗口缩略图
  width: number;           // 窗口宽度
  height: number;          // 窗口高度
}
```

**错误**:
- `permission_denied`: 缺少屏幕录制权限（macOS）

---

#### `get_window_thumbnail`

获取指定窗口的实时缩略图。

**参数**:
```typescript
interface GetThumbnailParams {
  window_id: string;
  max_width: number;
  max_height: number;
}
```

**返回**:
```typescript
interface Thumbnail {
  data: string;            // Base64 编码的 PNG
  width: number;
  height: number;
}
```

---

### 2. 录制控制 (Recording)

#### `start_recording`

开始录制指定窗口。

**参数**:
```typescript
interface StartRecordingParams {
  window_id: string;
  audio: {
    microphone: boolean;
    microphone_device_id?: string;
    system_audio: boolean;
  };
}
```

**返回**:
```typescript
interface RecordingStarted {
  project_id: string;
  start_time_ns: number;
}
```

**错误**:
- `permission_denied`: 缺少必要权限
- `window_not_found`: 窗口不存在
- `already_recording`: 已有录制进行中

---

#### `stop_recording`

停止当前录制。

**参数**: 无

**返回**:
```typescript
interface RecordingStopped {
  project_id: string;
  duration_ns: number;
  project_path: string;
}
```

**错误**:
- `not_recording`: 没有进行中的录制

---

#### `pause_recording`

暂停当前录制。

**参数**: 无

**返回**: `void`

**错误**:
- `not_recording`: 没有进行中的录制
- `already_paused`: 已经暂停

---

#### `resume_recording`

恢复已暂停的录制。

**参数**: 无

**返回**: `void`

**错误**:
- `not_recording`: 没有进行中的录制
- `not_paused`: 没有暂停

---

#### `get_recording_status`

获取当前录制状态。

**参数**: 无

**返回**:
```typescript
type RecordingStatus =
  | { status: "idle" }
  | {
      status: "recording";
      project_id: string;
      start_time_ns: number;
      elapsed_ns: number;
      is_paused: boolean;
    };
```

---

### 3. 工程管理 (Project)

#### `list_projects`

列出所有工程。

**参数**: 无

**返回**:
```typescript
interface ProjectSummary {
  project_id: string;
  created_at: string;      // ISO 8601
  updated_at: string;
  duration_ns: number;
  window_title: string;
  app_name: string;
  thumbnail?: string;      // Base64 编码
  has_exports: boolean;
  disk_size_bytes: number;
}

type ProjectList = ProjectSummary[];
```

---

#### `open_project`

打开指定工程。

**参数**:
```typescript
interface OpenProjectParams {
  project_id: string;
}
```

**返回**:
```typescript
interface ProjectData {
  // project.json 完整内容
  project_id: string;
  project_version: string;
  created_at: string;
  updated_at: string;
  recording: RecordingInfo;
  audio: AudioInfo;
  edit: EditSettings;
  render: RenderSettings;
  exports: ExportRecord[];
}
```

**错误**:
- `project_not_found`: 工程不存在
- `invalid_project`: 工程文件损坏

---

#### `delete_project`

删除指定工程。

**参数**:
```typescript
interface DeleteProjectParams {
  project_id: string;
}
```

**返回**:
```typescript
interface DeleteResult {
  freed_bytes: number;
}
```

**错误**:
- `project_not_found`: 工程不存在
- `io_error`: 文件删除失败

---

#### `open_project_folder`

在系统文件管理器中打开工程目录。

**参数**:
```typescript
interface OpenFolderParams {
  project_id: string;
}
```

**返回**: `void`

---

#### `save_project_settings`

保存工程设置（渲染配置、裁剪等）。

**参数**:
```typescript
interface SaveSettingsParams {
  project_id: string;
  edit?: {
    trim_in_ns?: number;
    trim_out_ns?: number;
  };
  render?: {
    template_id?: TemplateId;
    camera_strength?: CameraStrength;
    click_effect?: boolean;
    cursor_size?: CursorSize;
    cursor_color?: CursorColor;
  };
}
```

**返回**: `void`

---

### 4. 预览 (Preview)

#### `get_preview_frame`

获取指定时间点的预览帧。

**参数**:
```typescript
interface GetFrameParams {
  project_id: string;
  time_ns: number;
  width: number;           // 目标宽度
  height: number;          // 目标高度
}
```

**返回**:
```typescript
interface PreviewFrame {
  data: string;            // Base64 编码的 RGBA 数据或 PNG
  width: number;
  height: number;
  time_ns: number;
}
```

---

#### `start_preview_playback`

开始预览播放（流式传输帧到前端）。

**参数**:
```typescript
interface StartPlaybackParams {
  project_id: string;
  start_time_ns: number;
  playback_speed: number;  // 1.0 = 正常速度
}
```

**返回**: `void`

**事件**: 通过 Tauri 事件系统发送帧数据
```typescript
// 事件名: "preview_frame"
interface PreviewFrameEvent {
  frame_index: number;
  time_ns: number;
  data: string;            // Base64 PNG
}
```

---

#### `stop_preview_playback`

停止预览播放。

**参数**: 无

**返回**: `void`

---

#### `seek_preview`

跳转到指定时间点。

**参数**:
```typescript
interface SeekParams {
  project_id: string;
  time_ns: number;
}
```

**返回**: `void`

---

### 5. 导出 (Export)

#### `start_export`

开始导出任务。

**参数**:
```typescript
interface StartExportParams {
  project_id: string;
  preset: ResolutionPreset;
  output_path?: string;    // 可选自定义路径
}
```

**返回**:
```typescript
interface ExportStarted {
  export_id: string;
  estimated_duration_seconds: number;
}
```

**事件**: 通过 Tauri 事件系统发送进度
```typescript
// 事件名: "export_progress"
interface ExportProgressEvent {
  export_id: string;
  progress: number;        // 0.0 - 1.0
  eta_seconds: number;
  current_frame: number;
  total_frames: number;
}

// 事件名: "export_completed"
interface ExportCompletedEvent {
  export_id: string;
  output_path: string;
  file_size_bytes: number;
  duration_seconds: number;
}

// 事件名: "export_error"
interface ExportErrorEvent {
  export_id: string;
  error: string;
}
```

---

#### `cancel_export`

取消进行中的导出。

**参数**:
```typescript
interface CancelExportParams {
  export_id: string;
}
```

**返回**: `void`

---

#### `get_export_status`

获取导出状态。

**参数**:
```typescript
interface GetExportStatusParams {
  export_id: string;
}
```

**返回**:
```typescript
type ExportStatus =
  | { status: "idle" }
  | { status: "exporting"; progress: number; eta_seconds: number }
  | { status: "completed"; output_path: string }
  | { status: "cancelled" }
  | { status: "error"; message: string };
```

---

### 6. 权限 (Permissions) - macOS

#### `check_permissions`

检查应用权限状态。

**参数**: 无

**返回**:
```typescript
interface PermissionStatus {
  screen_recording: "granted" | "denied" | "not_determined";
  microphone: "granted" | "denied" | "not_determined";
  input_monitoring: "granted" | "denied" | "not_determined";
}
```

---

#### `request_permission`

请求指定权限。

**参数**:
```typescript
interface RequestPermissionParams {
  permission: "screen_recording" | "microphone" | "input_monitoring";
}
```

**返回**:
```typescript
interface RequestResult {
  granted: boolean;
}
```

---

#### `open_permission_settings`

打开系统设置中的权限页面。

**参数**:
```typescript
interface OpenSettingsParams {
  permission: "screen_recording" | "microphone" | "input_monitoring";
}
```

**返回**: `void`

---

### 7. 音频设备 (Audio)

#### `list_audio_devices`

列出可用的音频输入设备。

**参数**: 无

**返回**:
```typescript
interface AudioDevice {
  id: string;
  name: string;
  is_default: boolean;
  device_type: "microphone" | "system";
}

type AudioDeviceList = AudioDevice[];
```

---

### 8. 应用设置 (Settings)

#### `get_settings`

获取应用设置。

**参数**: 无

**返回**:
```typescript
interface AppSettings {
  shortcuts: {
    start_stop: string;    // 例如 "Ctrl+Shift+2"
  };
  default_render: RenderSettings;
  projects_path: string;
}
```

---

#### `update_settings`

更新应用设置。

**参数**:
```typescript
interface UpdateSettingsParams {
  shortcuts?: {
    start_stop?: string;
  };
  default_render?: Partial<RenderSettings>;
  projects_path?: string;
}
```

**返回**: `void`

---

## 事件订阅

前端需要监听以下 Tauri 事件：

```typescript
import { listen } from '@tauri-apps/api/event';

// 录制计时更新
listen<{ elapsed_ns: number }>('recording_tick', (event) => {
  console.log('Recording time:', event.payload.elapsed_ns);
});

// 预览帧
listen<PreviewFrameEvent>('preview_frame', (event) => {
  // 渲染帧到 Canvas
});

// 导出进度
listen<ExportProgressEvent>('export_progress', (event) => {
  // 更新进度条
});

// 导出完成
listen<ExportCompletedEvent>('export_completed', (event) => {
  // 显示完成通知
});

// 导出错误
listen<ExportErrorEvent>('export_error', (event) => {
  // 显示错误消息
});

// 窗口关闭（录制中）
listen<{ project_id: string }>('target_window_closed', (event) => {
  // 处理窗口关闭
});

// 磁盘空间警告
listen<{ available_bytes: number }>('low_disk_space', (event) => {
  // 显示警告
});
```

---

## 错误码

所有错误通过字符串标识符传递：

| 错误码 | 描述 |
|--------|------|
| `permission_denied` | 缺少必要的系统权限 |
| `window_not_found` | 指定窗口不存在 |
| `project_not_found` | 指定工程不存在 |
| `invalid_project` | 工程文件损坏或版本不兼容 |
| `already_recording` | 已有录制进行中 |
| `not_recording` | 没有进行中的录制 |
| `already_paused` | 录制已暂停 |
| `not_paused` | 录制未暂停 |
| `export_in_progress` | 已有导出任务进行中 |
| `io_error` | 文件 I/O 错误 |
| `encoding_error` | 视频编码错误 |
| `hardware_not_available` | 硬件编码器不可用 |
