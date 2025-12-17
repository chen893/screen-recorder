# 实施计划：智录屏（自动镜头跟随录屏应用）

**分支**: `001-auto-camera-recorder` | **日期**: 2025-12-17 | **规格**: [spec.md](./spec.md)
**输入**: 来自 `/specs/001-auto-camera-recorder/spec.md` 的功能规格

## 摘要

构建一款跨平台（Windows + macOS）桌面录屏应用，核心特性是"录完即成片"——录制结束后自动生成带有鼠标跟随镜头、点击特效和专业模板的宣传片风格视频，无需用户手动编辑关键帧。

**技术方案**：采用 Tauri 2.0 框架（Rust 后端 + Web 前端），利用平台原生屏幕采集 API（Windows Graphics Capture / ScreenCaptureKit），通过 FFmpeg 实现硬件加速编码，前端使用 React + WebGPU 实现实时预览渲染。

## 技术上下文

**语言/版本**: Rust 1.75+ (后端核心), TypeScript 5.x (前端 UI)
**主框架**: Tauri 2.0 (跨平台桌面应用框架)
**前端栈**: React 18 + Tailwind CSS + shadcn/ui
**主要依赖**:
- 屏幕采集: 平台原生 API (Windows Graphics Capture / ScreenCaptureKit) 通过 Rust 封装
- 视频编码: FFmpeg (ffmpeg-next crate) - 硬件加速 H.264
- 音频采集: cpal (跨平台音频库)
- 输入监听: rdev (鼠标事件) 或平台原生 Hook
- GPU 渲染: WebGPU (预览渲染)

**存储**: 本地文件系统 (工程目录结构 + JSONL 事件轨)
**测试**: Rust: cargo test; Frontend: Vitest + Playwright
**目标平台**: Windows 10/11, macOS 13+
**项目类型**: 单体桌面应用

**性能目标**:
- 录制帧率: 60fps (无明显卡顿)
- 预览加载: ≤ 3 秒
- 导出速度: ≥ 1.0x 实时 (硬编码)
- 鼠标采样: 120Hz

**约束**:
- 音画同步: ≤ 80ms 漂移
- 输出格式: MP4 (H.264 + AAC 48kHz)
- 画布比例: 16:9 固定
- 最大录制时长: 60 分钟

**规模/范围**:
- MVP: 单窗口录制
- 3 个内置模板
- 3 档镜头强度
- 720p/1080p/原始分辨率导出

## 宪法检查

*门禁：必须在 Phase 0 研究前通过。Phase 1 设计后需重新检查。*

### 原则符合性

| 原则 | 状态 | 说明 |
|------|------|------|
| 用户体验优先 | ✅ 符合 | 一键录制、默认模板、无时间轴编辑 |
| 跨平台一致性 | ✅ 符合 | Tauri + Rust 后端确保两平台功能一致；统一光标/编码参数 |
| 质量可验收 | ✅ 符合 | 规格中定义了所有可测量指标 (80ms 同步、3s 加载、20 次稳定性) |
| 简洁设计 | ✅ 符合 | 无 NLE 功能；参数分档位；仅 3 个模板 |
| 数据完整性 | ✅ 符合 | 目录工程结构、JSONL 增量写入、崩溃恢复设计 |

### 技术约束符合性

| 约束项 | 状态 | 说明 |
|--------|------|------|
| 目标平台 | ✅ 符合 | Windows 10/11, macOS 13+ |
| 输出格式 | ✅ 符合 | MP4 (H.264 + AAC 48kHz) |
| 画布比例 | ✅ 符合 | 16:9 固定 |
| 帧率/关键帧 | ✅ 符合 | 60fps, 2s 关键帧间隔 |
| 编码预设 | ✅ 符合 | 720p/1080p/原始 按规格码率 |
| 事件采集 | ✅ 符合 | 120Hz 采样、归一化坐标、JSONL 存储 |

**门禁结果: 通过 ✅**

## 项目结构

### 文档（本功能）

```text
specs/001-auto-camera-recorder/
├── plan.md              # 本文件
├── research.md          # Phase 0 输出
├── data-model.md        # Phase 1 输出
├── quickstart.md        # Phase 1 输出
├── contracts/           # Phase 1 输出 (IPC 接口定义)
└── tasks.md             # Phase 2 输出 (/speckit.tasks)
```

### 源代码（仓库根目录）

```text
src-tauri/
├── src/
│   ├── main.rs              # Tauri 入口
│   ├── capture/             # 屏幕采集模块
│   │   ├── mod.rs
│   │   ├── windows.rs       # Windows Graphics Capture
│   │   └── macos.rs         # ScreenCaptureKit
│   ├── events/              # 事件采集模块
│   │   ├── mod.rs
│   │   ├── mouse.rs         # 鼠标位置/点击
│   │   └── window.rs        # 窗口几何变化
│   ├── audio/               # 音频采集模块
│   │   ├── mod.rs
│   │   ├── microphone.rs
│   │   └── system.rs        # 系统音频（平台相关）
│   ├── project/             # 工程管理模块
│   │   ├── mod.rs
│   │   ├── storage.rs       # 文件 I/O
│   │   └── schema.rs        # project.json 结构
│   ├── camera/              # 自动镜头算法
│   │   ├── mod.rs
│   │   ├── track.rs         # 镜头轨生成
│   │   └── smooth.rs        # 平滑/阻尼算法
│   ├── export/              # 导出渲染模块
│   │   ├── mod.rs
│   │   ├── encoder.rs       # FFmpeg 封装
│   │   ├── template.rs      # 模板渲染
│   │   └── cursor.rs        # 光标/点击特效
│   └── commands.rs          # Tauri IPC 命令
├── Cargo.toml
└── tauri.conf.json

src/                         # 前端 (React)
├── components/
│   ├── window-picker/       # 窗口选择器
│   ├── recording-bar/       # 录制悬浮条
│   ├── preview/             # 预览播放器
│   │   ├── player.tsx
│   │   ├── timeline.tsx
│   │   └── webgpu-renderer.ts
│   ├── settings/            # 设置面板
│   │   ├── template-picker.tsx
│   │   ├── camera-strength.tsx
│   │   └── export-options.tsx
│   └── project-list/        # 工程列表
├── pages/
│   ├── home.tsx             # 首页/工程列表
│   ├── setup.tsx            # 录制前设置
│   └── editor.tsx           # 预览/编辑页
├── services/
│   ├── tauri-bridge.ts      # IPC 封装
│   ├── project-store.ts     # 工程状态管理
│   └── permission.ts        # 权限检测
├── hooks/
│   └── use-recording.ts     # 录制状态 Hook
├── App.tsx
├── main.tsx
└── index.html

tests/
├── rust/
│   ├── unit/                # Rust 单元测试
│   └── integration/         # Rust 集成测试
└── e2e/                     # Playwright E2E 测试
```

**结构决策**: 采用 Tauri 标准结构，Rust 核心模块按功能域划分（capture/events/audio/camera/export），前端按页面+组件组织。不引入 monorepo 结构，保持单项目简洁性。

## 复杂度追踪

> **仅当宪法检查存在需要论证的违规时填写**

无违规，无需记录。
