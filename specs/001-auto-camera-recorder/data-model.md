# 数据模型：智录屏

**分支**: `001-auto-camera-recorder` | **日期**: 2025-12-17

## 概述

本文档定义了智录屏应用的核心数据实体、属性、关系及验证规则。所有数据均存储在本地文件系统。

---

## 实体关系图

```
┌─────────────────────────────────────────────────────────────────┐
│                          Project                                 │
│  (工程目录)                                                       │
├─────────────────────────────────────────────────────────────────┤
│  project.json ─────────────────────────────┐                    │
│  raw/recording.mp4                          │                    │
│  meta/events.jsonl ────┐                   │                    │
│  meta/window.jsonl ────┤                   │                    │
│  exports/*.mp4         │                   │                    │
└────────────────────────┼───────────────────┼────────────────────┘
                         │                   │
                         ▼                   ▼
              ┌──────────────────┐  ┌─────────────────┐
              │   Event Track    │  │  Project Meta   │
              │   (事件轨)        │  │  (工程元数据)    │
              └──────────────────┘  └─────────────────┘
                         │                   │
                         │                   ▼
                         │         ┌─────────────────┐
                         │         │  Render Config  │
                         │         │  (渲染配置)      │
                         │         └─────────────────┘
                         │                   │
                         ▼                   ▼
              ┌──────────────────┐  ┌─────────────────┐
              │  Camera Track    │  │    Template     │
              │  (镜头轨，运行时)  │  │    (模板)       │
              └──────────────────┘  └─────────────────┘
```

---

## 实体定义

### 1. Project (工程)

工程是核心实体，代表一次完整的录制会话及其衍生资产。

**存储位置**:
- Windows: `%USERPROFILE%\Videos\智录屏\Projects\{project_id}\`
- macOS: `~/Movies/智录屏/Projects/{project_id}/`

**目录结构**:
```
{project_id}/
├── project.json          # 工程元数据和配置
├── raw/
│   └── recording.mp4     # 原始录制（不含系统光标）
├── meta/
│   ├── events.jsonl      # 鼠标/点击事件轨
│   └── window.jsonl      # 窗口几何变化轨
└── exports/
    └── {timestamp}_{preset}.mp4  # 导出产物
```

#### project.json 结构

```typescript
interface Project {
  // 元数据
  project_version: "1.0";
  project_id: string;           // UUID v4
  created_at: string;           // ISO 8601
  updated_at: string;           // ISO 8601

  // 录制信息
  recording: {
    duration_ns: number;        // 总时长（纳秒）
    fps: number;                // 录制帧率
    width: number;              // 原始宽度（像素）
    height: number;             // 原始高度（像素）
    has_cursor: false;          // 必须为 false（光标由渲染器绘制）
    window_title: string;       // 目标窗口标题
    app_name: string;           // 目标应用名称
  };

  // 音频信息
  audio: {
    has_microphone: boolean;
    microphone_device?: string;
    has_system_audio: boolean;
    sample_rate: 48000;
  };

  // 编辑设置
  edit: {
    trim_in_ns: number;         // 裁剪起点（纳秒）
    trim_out_ns: number;        // 裁剪终点（纳秒）
  };

  // 渲染配置
  render: {
    template_id: TemplateId;
    camera_strength: CameraStrength;
    click_effect: boolean;
    cursor_style: CursorStyle;
    cursor_size: CursorSize;
    cursor_color: CursorColor;
  };

  // 导出历史
  exports: ExportRecord[];
}

type TemplateId = "clean_light" | "dark_studio" | "blur_backdrop";
type CameraStrength = "soft" | "balanced" | "strong";
type CursorStyle = "arrow";  // MVP 仅支持箭头
type CursorSize = "small" | "medium" | "large";
type CursorColor = "white" | "black";

interface ExportRecord {
  timestamp: string;            // ISO 8601
  preset: ResolutionPreset;
  file_name: string;
  file_size_bytes: number;
  duration_ns: number;          // 导出后实际时长
}

type ResolutionPreset = "720p" | "1080p" | "original";
```

**验证规则**:
- `project_version` 必须匹配当前支持版本
- `duration_ns > 0`
- `trim_in_ns >= 0 && trim_in_ns < trim_out_ns`
- `trim_out_ns <= duration_ns`
- `fps > 0 && fps <= 60`

---

### 2. Event Track (事件轨)

记录鼠标移动、点击和滚轮事件的时间序列数据。

**存储格式**: JSONL（每行一个 JSON 对象），便于增量追加和部分读取。

**文件**: `meta/events.jsonl`

#### 事件类型

```typescript
// 鼠标移动事件
interface MouseMoveEvent {
  t_ns: number;              // 相对录制开始的时间戳（纳秒）
  type: "mouse_move";
  in_window: boolean;        // 鼠标是否在目标窗口内
  x_norm?: number;           // 归一化 X 坐标 [0, 1]，in_window=false 时无
  y_norm?: number;           // 归一化 Y 坐标 [0, 1]
  // 调试字段（可选）
  global_x_px?: number;      // 全局屏幕 X（像素）
  global_y_px?: number;      // 全局屏幕 Y（像素）
}

// 鼠标按下事件
interface MouseDownEvent {
  t_ns: number;
  type: "mouse_down";
  button: "left" | "right";
  in_window: boolean;
  x_norm?: number;
  y_norm?: number;
}

// 鼠标抬起事件
interface MouseUpEvent {
  t_ns: number;
  type: "mouse_up";
  button: "left" | "right";
  in_window: boolean;
  x_norm?: number;
  y_norm?: number;
}

// 滚轮事件（可选）
interface ScrollEvent {
  t_ns: number;
  type: "scroll";
  delta_x: number;
  delta_y: number;
  in_window: boolean;
  x_norm?: number;
  y_norm?: number;
}

type Event = MouseMoveEvent | MouseDownEvent | MouseUpEvent | ScrollEvent;
```

**示例数据**:
```jsonl
{"t_ns":0,"type":"mouse_move","in_window":true,"x_norm":0.5,"y_norm":0.5}
{"t_ns":8333333,"type":"mouse_move","in_window":true,"x_norm":0.52,"y_norm":0.48}
{"t_ns":100000000,"type":"mouse_down","button":"left","in_window":true,"x_norm":0.55,"y_norm":0.45}
{"t_ns":150000000,"type":"mouse_up","button":"left","in_window":true,"x_norm":0.55,"y_norm":0.45}
```

**验证规则**:
- `t_ns` 必须单调递增
- `in_window=true` 时，`x_norm` 和 `y_norm` 必须存在且在 `[0, 1]` 范围内
- `in_window=false` 时，`x_norm` 和 `y_norm` 应为 null/undefined

---

### 3. Window Track (窗口几何轨)

记录目标窗口的位置、尺寸和 DPI 变化。

**存储格式**: JSONL

**文件**: `meta/window.jsonl`

```typescript
interface WindowGeometryEvent {
  t_ns: number;              // 时间戳（纳秒）
  type: "window_geometry";
  x: number;                 // 窗口左上角 X（屏幕像素）
  y: number;                 // 窗口左上角 Y（屏幕像素）
  width: number;             // 窗口宽度（像素）
  height: number;            // 窗口高度（像素）
  dpi_scale: number;         // DPI 缩放因子
}

interface WindowClosedEvent {
  t_ns: number;
  type: "window_closed";
}

type WindowEvent = WindowGeometryEvent | WindowClosedEvent;
```

**示例数据**:
```jsonl
{"t_ns":0,"type":"window_geometry","x":100,"y":100,"width":1920,"height":1080,"dpi_scale":1.0}
{"t_ns":5000000000,"type":"window_geometry","x":200,"y":150,"width":1920,"height":1080,"dpi_scale":1.0}
```

---

### 4. Camera Track (镜头轨)

**运行时实体**：基于 Event Track 和 Camera Strength 动态计算，不持久化存储。

```typescript
interface CameraFrame {
  frame_index: number;
  t_ns: number;
  // 镜头变换参数
  center_x: number;          // 镜头中心 X [0, 1]
  center_y: number;          // 镜头中心 Y [0, 1]
  zoom: number;              // 缩放倍数 (>= 1.0)
}

// 镜头预设参数
interface CameraPreset {
  name: CameraStrength;
  base_zoom: number;         // 基础缩放
  dead_zone_x: number;       // 死区宽度 [0, 1]
  dead_zone_y: number;       // 死区高度 [0, 1]
  smoothing_ms: number;      // 平滑时间常数
  click_zoom_delta: number;  // 点击时额外缩放
  click_duration_ms: number; // 点击缩放持续时间
}

// 预设值（来自规格）
const CAMERA_PRESETS: Record<CameraStrength, CameraPreset> = {
  soft: {
    name: "soft",
    base_zoom: 1.05,
    dead_zone_x: 0.45,
    dead_zone_y: 0.45,
    smoothing_ms: 240,
    click_zoom_delta: 0.04,
    click_duration_ms: 180,
  },
  balanced: {
    name: "balanced",
    base_zoom: 1.15,
    dead_zone_x: 0.35,
    dead_zone_y: 0.35,
    smoothing_ms: 200,
    click_zoom_delta: 0.06,
    click_duration_ms: 220,
  },
  strong: {
    name: "strong",
    base_zoom: 1.30,
    dead_zone_x: 0.25,
    dead_zone_y: 0.25,
    smoothing_ms: 160,
    click_zoom_delta: 0.08,
    click_duration_ms: 260,
  },
};
```

---

### 5. Template (模板)

**静态配置**：内置于应用中，用户选择模板 ID。

```typescript
interface Template {
  id: TemplateId;
  name: string;
  description: string;

  // 背景
  background: {
    type: "solid" | "gradient" | "blur";
    // solid
    color?: string;           // CSS 颜色
    // gradient
    gradient_start?: string;
    gradient_end?: string;
    gradient_angle?: number;  // 度
    // blur
    blur_radius?: number;     // 像素
    darken?: number;          // 0-1
  };

  // 内容框
  content_frame: {
    padding_percent: number;  // 边距百分比（基于画布短边）
    corner_radius_px: number; // 圆角半径（1080p 基准）
    border_width_px: number;  // 边框宽度
    border_color: string;     // 边框颜色
    border_opacity: number;   // 边框透明度 0-1
  };

  // 阴影
  shadow: {
    enabled: boolean;
    offset_x_px: number;
    offset_y_px: number;
    blur_px: number;
    spread_px: number;
    color: string;
    opacity: number;
  };
}

// 内置模板（来自规格）
const TEMPLATES: Template[] = [
  {
    id: "clean_light",
    name: "Clean Light",
    description: "浅色简洁风格，适合白色背景应用",
    background: {
      type: "gradient",
      gradient_start: "#f5f5f5",
      gradient_end: "#e0e0e0",
      gradient_angle: 135,
    },
    content_frame: {
      padding_percent: 8,
      corner_radius_px: 16,
      border_width_px: 1,
      border_color: "#000000",
      border_opacity: 0.1,
    },
    shadow: {
      enabled: true,
      offset_x_px: 0,
      offset_y_px: 8,
      blur_px: 24,
      spread_px: 0,
      color: "#000000",
      opacity: 0.15,
    },
  },
  {
    id: "dark_studio",
    name: "Dark Studio",
    description: "深色专业风格，适合深色主题应用",
    background: {
      type: "solid",
      color: "#1a1a1a",
    },
    content_frame: {
      padding_percent: 10,
      corner_radius_px: 18,
      border_width_px: 0,
      border_color: "transparent",
      border_opacity: 0,
    },
    shadow: {
      enabled: true,
      offset_x_px: 0,
      offset_y_px: 12,
      blur_px: 48,
      spread_px: 0,
      color: "#000000",
      opacity: 0.4,
    },
  },
  {
    id: "blur_backdrop",
    name: "Blur Backdrop",
    description: "模糊背景风格，使用录制首帧作为背景",
    background: {
      type: "blur",
      blur_radius: 60,
      darken: 0.3,
    },
    content_frame: {
      padding_percent: 8,
      corner_radius_px: 16,
      border_width_px: 1,
      border_color: "#ffffff",
      border_opacity: 0.2,
    },
    shadow: {
      enabled: true,
      offset_x_px: 0,
      offset_y_px: 8,
      blur_px: 24,
      spread_px: 0,
      color: "#000000",
      opacity: 0.2,
    },
  },
];
```

---

### 6. Export (导出)

导出产物存储在工程的 `exports/` 目录中。

**文件命名**: `{ISO8601_timestamp}_{preset}.mp4`

**编码参数**:

```typescript
interface ExportConfig {
  preset: ResolutionPreset;
  resolution: { width: number; height: number };
  bitrate: number;           // bps
  fps: number;
  keyframe_interval: number; // 帧数
  audio_bitrate: number;     // bps
  audio_sample_rate: 48000;
}

const EXPORT_PRESETS: Record<ResolutionPreset, ExportConfig> = {
  "720p": {
    preset: "720p",
    resolution: { width: 1280, height: 720 },
    bitrate: 6_000_000,
    fps: 60,
    keyframe_interval: 120,
    audio_bitrate: 128_000,
    audio_sample_rate: 48000,
  },
  "1080p": {
    preset: "1080p",
    resolution: { width: 1920, height: 1080 },
    bitrate: 12_000_000,
    fps: 60,
    keyframe_interval: 120,
    audio_bitrate: 192_000,
    audio_sample_rate: 48000,
  },
  "original": {
    preset: "original",
    // resolution 根据源视频动态计算，最长边 <= 3840
    resolution: { width: 0, height: 0 },
    bitrate: 20_000_000,  // 动态调整
    fps: 60,
    keyframe_interval: 120,
    audio_bitrate: 192_000,
    audio_sample_rate: 48000,
  },
};
```

---

## 状态转换

### 工程生命周期

```
[不存在] ──(开始录制)──▶ [录制中] ──(停止录制)──▶ [预览中]
                            │                         │
                            │                         ├──(调整设置)──▶ [预览中]
                            │                         │
                            │                         ├──(导出)──▶ [导出中] ──▶ [预览中]
                            │                         │
                            │                         └──(删除)──▶ [不存在]
                            │
                            └──(窗口关闭/崩溃)──▶ [可恢复]
```

### 录制状态

```typescript
type RecordingState =
  | { status: "idle" }
  | { status: "recording"; start_time: number; project_id: string }
  | { status: "paused"; start_time: number; project_id: string; paused_at: number }
  | { status: "stopping" };
```

### 导出状态

```typescript
type ExportState =
  | { status: "idle" }
  | { status: "exporting"; progress: number; eta_seconds: number }
  | { status: "completed"; file_path: string }
  | { status: "cancelled" }
  | { status: "error"; message: string };
```

---

## 索引与查询

### 工程列表查询

应用启动时扫描工程目录，读取每个工程的 `project.json` 构建列表。

**排序**: 按 `updated_at` 降序（最近使用优先）

**缓存**: 列表可缓存在应用设置中，启动时增量更新。

### 事件轨查询

事件轨按时间排序存储，支持以下查询模式：

1. **全量读取**: 预览/导出时读取全部事件
2. **时间范围查询**: 根据 trim 范围过滤事件
3. **流式读取**: 录制时追加写入，不需要读取

---

## 数据迁移

### 版本兼容性

`project_version` 字段用于处理未来的格式变更：

```typescript
function migrateProject(project: unknown): Project {
  const version = (project as any).project_version;

  switch (version) {
    case "1.0":
      return project as Project;
    // 未来版本迁移
    // case "1.1":
    //   return migrateFrom1_1(project);
    default:
      throw new Error(`Unsupported project version: ${version}`);
  }
}
```
