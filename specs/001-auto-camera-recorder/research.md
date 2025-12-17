# 技术研究报告：智录屏

**分支**: `001-auto-camera-recorder` | **日期**: 2025-12-17

## 概述

本文档记录了智录屏项目的技术选型研究和决策，涵盖跨平台框架、屏幕采集、视频编码、音频处理和 UI 渲染等核心技术领域。

---

## 1. 跨平台桌面框架

### 决策: Tauri 2.0

### 理由

1. **资源效率**: Tauri 应用内存占用 30-40MB（对比 Electron 200-300MB），安装包 < 10MB（对比 Electron 80-120MB）
2. **启动速度**: ~200ms（对比 Electron 1-2s）
3. **原生集成**: Rust 后端可直接调用平台原生 API，无需通过 Node.js 桥接
4. **已验证场景**: 开源项目 Cap（录屏应用）使用 Tauri 构建，仅 3MB，证明技术可行性
5. **生态增长**: 2025 年采用率同比增长 35%，社区活跃

### 考虑过的替代方案

| 框架 | 优势 | 劣势 | 不选择原因 |
|------|------|------|------------|
| Electron | 生态成熟、文档丰富 | 资源占用高、包体大 | 录屏应用需要高性能，Electron 资源开销不可接受 |
| Flutter | 原生编译、性能好 | 需学习 Dart、桌面生态较新 | 团队无 Dart 经验，Rust 更适合底层系统操作 |
| Qt | 跨平台成熟、C++ 性能 | 学习曲线陡峭、许可证复杂 | 现代 Web UI 开发效率更高 |

---

## 2. 屏幕采集 API

### 决策: 平台原生 API + Rust 封装

- **Windows**: Windows Graphics Capture API (Windows 10 1903+)
- **macOS**: ScreenCaptureKit (macOS 12.3+)

### 理由

1. **硬件加速**: 两个 API 都直接利用 GPU，采集性能最优
2. **光标控制**: 支持排除系统光标（符合规格要求）
3. **窗口级采集**: 原生支持单窗口采集，无需裁剪
4. **权限集成**: ScreenCaptureKit 与 macOS 权限系统深度集成

### Rust 实现方式

```rust
// 依赖 crate
// Windows: windows-rs (官方 Windows API 绑定)
// macOS: screencapturekit-rs 或 objc2 + metal-rs

// 抽象层接口
pub trait ScreenCapture {
    fn list_windows() -> Vec<WindowInfo>;
    fn start_capture(window_id: WindowId, config: CaptureConfig) -> CaptureStream;
    fn stop_capture();
}
```

### 考虑过的替代方案

| 方案 | 不选择原因 |
|------|------------|
| scap crate | 开发中，API 不稳定，功能不完整 |
| OBS 虚拟相机 | 引入外部依赖，用户体验差 |
| GStreamer | 过于复杂，学习成本高 |

---

## 3. 视频编码

### 决策: FFmpeg (通过 ffmpeg-next crate)

### 硬件编码器优先级

**macOS**:
1. VideoToolbox (`h264_videotoolbox`) - M 系列芯片媒体引擎，Intel Mac 支持 Quick Sync

**Windows**:
1. NVENC (`h264_nvenc`) - NVIDIA GPU
2. Quick Sync (`h264_qsv`) - Intel 6 代+ 核显
3. AMF (`h264_amf`) - AMD GPU

**回退**: libx264 软编码

### 理由

1. **工业标准**: FFmpeg 是视频处理领域最成熟的库
2. **硬件覆盖**: 支持所有主流 GPU 的硬件编码器
3. **Rust 绑定**: ffmpeg-next crate 提供安全的 Rust API
4. **性能**: 硬件编码可达 2-5x 实时速度

### 编码参数配置

```rust
// 720p 预设
EncoderConfig {
    resolution: (1280, 720),
    bitrate: 6_000_000,  // 6 Mbps
    fps: 60,
    keyframe_interval: 120,  // 2 秒 @ 60fps
}

// 1080p 预设
EncoderConfig {
    resolution: (1920, 1080),
    bitrate: 12_000_000,  // 12 Mbps
    fps: 60,
    keyframe_interval: 120,
}
```

### 考虑过的替代方案

| 方案 | 不选择原因 |
|------|------------|
| GStreamer | 学习曲线陡峭，文档较差 |
| 原生 MediaFoundation/AVFoundation | 需要两套实现，维护成本高 |
| WebCodecs | 仅 Web 可用，功能受限 |

---

## 4. 音频采集

### 决策: cpal crate + 平台特定系统音频

### 实现策略

**麦克风**: cpal (跨平台音频库)
- 统一 API 枚举设备、采集音频
- 支持 WASAPI (Windows) 和 Core Audio (macOS)

**系统音频**:
- Windows: WASAPI Loopback Mode（原生支持）
- macOS: ScreenCaptureKit 音频采集（macOS 13+，无需虚拟设备）

### 理由

1. **简化实现**: cpal 提供跨平台抽象，减少平台特定代码
2. **macOS 系统音频**: ScreenCaptureKit 解决了传统 macOS 需要虚拟音频设备的问题
3. **同步**: 所有音频使用相同时钟源，便于音画同步

### 音频参数

```rust
AudioConfig {
    sample_rate: 48000,  // 48 kHz
    channels: 2,         // 立体声
    format: f32,         // 浮点采样
    codec: AAC,          // 输出编码
    bitrate: 192_000,    // 192 kbps
}
```

### 考虑过的替代方案

| 方案 | 不选择原因 |
|------|------------|
| PortAudio | C 库，Rust 绑定维护不活跃 |
| BlackHole/Soundflower | 需要用户安装额外软件，体验差 |
| 仅麦克风 | 系统音频对演示视频价值很高 |

---

## 5. 鼠标事件采集

### 决策: 平台原生 Hook + 限频采样

### 实现策略

**Windows**: `SetWindowsHookEx` + `WH_MOUSE_LL`
**macOS**: `CGEvent` tap + `kCGEventMouseMoved`

### 采样策略

```rust
// 事件驱动 + 限频
struct MouseSampler {
    last_sample_time: Instant,
    min_interval: Duration::from_micros(8333),  // 120Hz
}

impl MouseSampler {
    fn on_mouse_event(&mut self, event: MouseEvent) -> Option<SampledEvent> {
        let now = Instant::now();
        if now.duration_since(self.last_sample_time) >= self.min_interval {
            self.last_sample_time = now;
            Some(self.normalize_coordinates(event))
        } else {
            // 点击事件始终记录
            if event.is_click() {
                Some(self.normalize_coordinates(event))
            } else {
                None
            }
        }
    }
}
```

### 坐标归一化

```rust
struct NormalizedCoord {
    x_norm: f64,  // [0, 1]，相对窗口内容区左上角
    y_norm: f64,  // [0, 1]
    in_window: bool,
    t_ns: i64,    // 纳秒时间戳，相对录制开始
}
```

### 理由

1. **高精度**: 原生 Hook 可捕获所有鼠标事件
2. **低延迟**: 直接获取系统事件，无额外延迟
3. **限频策略**: 避免存储过多数据，120Hz 足够平滑

### 考虑过的替代方案

| 方案 | 不选择原因 |
|------|------------|
| rdev crate | 功能足够但可能需要更底层控制 |
| 轮询方式 | 可能错过事件，精度不如事件驱动 |

---

## 6. 实时预览渲染

### 决策: WebGPU

### 理由

1. **GPU 加速**: 直接在 GPU 上执行镜头变换和模板渲染
2. **低延迟**: 单帧处理时间 ~1ms
3. **现代 API**: WebGL 的继任者，更好的性能和功能
4. **Tauri 集成**: 内置 WebView 支持 WebGPU

### 渲染管线

```
源帧 → GPU 纹理上传 → 镜头变换着色器 → 模板合成着色器 → Canvas 显示
```

### 着色器职责

1. **镜头变换**: 根据 Camera Track 数据执行平移/缩放
2. **模板合成**: 绘制背景、应用圆角、添加阴影
3. **光标渲染**: 叠加产品光标和点击特效

### 考虑过的替代方案

| 方案 | 不选择原因 |
|------|------------|
| Canvas 2D | 性能不足以支持 60fps 1080p |
| WebGL | API 较老，WebGPU 是更好的选择 |
| 原生渲染 | 需要两套实现，复杂度高 |

---

## 7. 自动镜头算法

### 决策: 弹簧阻尼模型 + 死区控制

### 算法设计

```rust
struct CameraState {
    position: Vec2,      // 当前镜头中心 [0, 1]
    velocity: Vec2,      // 当前速度
    zoom: f64,           // 当前缩放
    target_position: Vec2,
    target_zoom: f64,
}

impl CameraState {
    fn update(&mut self, dt: f64, preset: CameraPreset) {
        // 弹簧阻尼位置更新
        let spring_force = (self.target_position - self.position) * preset.spring_k;
        let damping_force = -self.velocity * preset.damping;
        let acceleration = spring_force + damping_force;

        self.velocity += acceleration * dt;
        self.position += self.velocity * dt;

        // 缩放平滑插值
        self.zoom = lerp(self.zoom, self.target_zoom, preset.zoom_smoothing * dt);

        // 边界夹紧
        self.clamp_to_bounds();
    }
}
```

### 预设参数（来自规格）

| 档位 | baseZoom | dead-zone | 平滑时间 | clickZoomDelta |
|------|----------|-----------|----------|----------------|
| Soft | 1.05 | 0.45 | 240ms | +0.04 |
| Balanced | 1.15 | 0.35 | 200ms | +0.06 |
| Strong | 1.30 | 0.25 | 160ms | +0.08 |

### 死区实现

```rust
fn apply_dead_zone(mouse_pos: Vec2, preset: &CameraPreset) -> Option<Vec2> {
    let center = Vec2::new(0.5, 0.5);
    let offset = mouse_pos - center;

    // 死区内不更新目标
    if offset.x.abs() < preset.dead_zone.x &&
       offset.y.abs() < preset.dead_zone.y {
        return None;
    }

    Some(mouse_pos)
}
```

---

## 8. 前端 UI 框架

### 决策: React 18 + Tailwind CSS + shadcn/ui

### 理由

1. **生态成熟**: React 拥有最大的组件生态和社区支持
2. **TypeScript**: 完整的类型安全支持
3. **shadcn/ui**: 现代、可定制的组件库，基于 Radix UI
4. **Tailwind**: 快速样式开发，与 shadcn/ui 完美集成
5. **Tauri 模板**: 官方提供 React + shadcn/ui 模板

### 状态管理

使用 Zustand 进行轻量级状态管理：

```typescript
// project-store.ts
interface ProjectStore {
    currentProject: Project | null;
    settings: ExportSettings;
    setTemplate: (template: TemplateId) => void;
    setCameraStrength: (strength: CameraStrength) => void;
}
```

### 考虑过的替代方案

| 方案 | 不选择原因 |
|------|------------|
| Svelte | 生态较小，组件库选择少 |
| Vue | 团队更熟悉 React |
| Solid | 较新，社区和资源较少 |

---

## 9. 测试策略

### 决策: 分层测试

| 层级 | 工具 | 覆盖范围 |
|------|------|----------|
| Rust 单元 | cargo test | 核心算法（镜头、编码参数） |
| Rust 集成 | cargo test | 模块间交互（采集→存储） |
| 前端单元 | Vitest | 组件、Hooks |
| E2E | Playwright | 完整用户流程 |

### 性能 Benchmark

```rust
#[bench]
fn bench_camera_algorithm(b: &mut Bencher) {
    // 验证单帧镜头计算 < 1ms
}

#[bench]
fn bench_event_serialization(b: &mut Bencher) {
    // 验证 JSONL 写入性能
}
```

---

## 10. 权限处理（macOS）

### 需要的权限

1. **Screen Recording**: 必须，否则无法采集屏幕
2. **Microphone**: 仅当用户启用麦克风时请求
3. **Input Monitoring**: 用于鼠标事件采集（可选，影响跟随功能）

### 实现策略

使用 Tauri 权限插件或自定义 Rust 代码检测和请求权限：

```rust
// macOS 权限检测
#[cfg(target_os = "macos")]
pub fn check_screen_recording_permission() -> PermissionStatus {
    // 使用 CGPreflightScreenCaptureAccess / CGRequestScreenCaptureAccess
}

pub fn open_system_preferences(pane: &str) {
    // 打开系统偏好设置到指定面板
}
```

### 用户体验

1. 首次启动检测权限状态
2. 缺少权限时显示引导 UI
3. 提供"打开系统设置"按钮
4. 缺少输入监控权限时警告但允许继续（功能降级）

---

## 总结

所有技术选型均已确认，无需进一步澄清。选型依据：

1. **性能优先**: Tauri + Rust + 原生 API 确保最佳性能
2. **跨平台一致**: 统一的 Rust 后端 + Web 前端
3. **成熟稳定**: FFmpeg、React 等均为成熟技术
4. **符合宪法**: 所有选型符合项目宪法中的原则和约束
