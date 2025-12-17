# 智录屏 - 完整功能实现计划

## 概述

本计划将实现智录屏应用的所有核心功能，从屏幕捕获到最终视频导出。预计新增约 2500-3200 行 Rust 代码和 300-400 行 TypeScript 代码。

## 阶段 1: 屏幕捕获与视频编码 (核心基础)

### 目标
实现实时屏幕捕获和 H.264 视频编码，将捕获的帧写入视频文件。

### 实现步骤

1. **添加依赖** (`src-tauri/Cargo.toml`)
   ```toml
   ffmpeg-next = "7"
   parking_lot = "0.12"
   crossbeam-channel = "0.5"
   ```

2. **创建编码器模块** (`src-tauri/src/encoder/mod.rs`)
   - FFmpeg 初始化和资源管理
   - H.264 编码器配置 (硬件加速优先: NVENC/QSV/AMF)
   - 帧队列和异步写入
   - 码率配置: 720p=6Mbps, 1080p=12Mbps, Original=16-35Mbps

3. **实现 Windows Graphics Capture** (`src-tauri/src/capture/windows.rs`)
   - 使用 `windows` crate 的 Graphics.Capture API
   - 创建 Direct3D11CaptureFramePool
   - 实现帧回调，转换为 BGRA 格式
   - 目标帧率: 60fps

4. **录制会话管理** (`src-tauri/src/capture/session.rs`)
   - 新建 `RecordingSession` 结构体
   - 管理捕获线程和编码线程
   - 实现 start/pause/resume/stop 生命周期
   - 帧时间戳同步

5. **更新命令处理** (`src-tauri/src/commands.rs`)
   - `start_recording`: 创建并启动 RecordingSession
   - `stop_recording`: 停止会话，完成视频文件
   - `pause_recording` / `resume_recording`: 暂停/恢复捕获

### 输出文件
- `{project_dir}/raw.mp4` - 原始录制视频

### 验收标准
- 60fps 捕获无明显卡顿
- 视频文件可正常播放
- CPU 占用 < 15%

---

## 阶段 2: 鼠标事件捕获

### 目标
捕获全局鼠标事件（移动、点击），存储为 JSONL 格式用于后续镜头跟随。

### 实现步骤

1. **创建事件模块** (`src-tauri/src/events/mod.rs`)
   - 定义事件类型: MouseMove, MouseClick, WindowFocus
   - 时间戳使用纳秒精度

2. **Windows 鼠标钩子** (`src-tauri/src/events/mouse_windows.rs`)
   - 使用 `SetWindowsHookExW` 安装 WH_MOUSE_LL 钩子
   - 低延迟事件队列 (crossbeam-channel)
   - 坐标转换为录制窗口相对坐标

3. **JSONL 存储** (`src-tauri/src/events/storage.rs`)
   - 异步写入 `{project_dir}/events.jsonl`
   - 格式: `{"t":123456789,"type":"move","x":100,"y":200}`
   - 缓冲写入，每 100ms flush

4. **集成到录制流程**
   - 录制开始时启动事件捕获
   - 录制停止时关闭钩子并 flush 文件

### 输出文件
- `{project_dir}/events.jsonl` - 事件轨道

### 验收标准
- 事件时间戳与视频帧对齐 (误差 < 16ms)
- 不影响系统鼠标响应速度

---

## 阶段 3: 自动镜头算法

### 目标
基于鼠标事件计算虚拟摄像机轨迹，实现平滑的镜头跟随效果。

### 实现步骤

1. **创建镜头模块** (`src-tauri/src/camera/mod.rs`)
   - `CameraTrack` 结构体存储关键帧
   - 时间轴采样 (每 100ms 一个采样点)

2. **Spring-Damping 平滑算法** (`src-tauri/src/camera/spring.rs`)
   ```rust
   struct SpringDamper {
       position: Vec2,
       velocity: Vec2,
       stiffness: f32,  // 弹簧刚度
       damping: f32,    // 阻尼系数
   }
   ```
   - Soft: stiffness=2.0, damping=0.8
   - Balanced: stiffness=4.0, damping=0.6
   - Strong: stiffness=8.0, damping=0.4

3. **兴趣点检测** (`src-tauri/src/camera/focus.rs`)
   - 点击位置权重最高
   - 鼠标移动方向预测
   - 边界约束 (不超出屏幕)

4. **轨迹预计算**
   - 录制完成后批量计算
   - 输出 `{project_dir}/camera.jsonl`
   - 格式: `{"t":0,"x":960,"y":540,"zoom":1.0}`

### 验收标准
- 镜头移动平滑无抖动
- 三档强度有明显区分
- 预计算 < 1秒/分钟视频

---

## 阶段 4: 导出渲染管线

### 目标
将原始视频与镜头轨迹合成，应用模板效果，输出最终视频。

### 实现步骤

1. **创建导出模块** (`src-tauri/src/export/mod.rs`)
   - 导出任务队列
   - 进度报告 (Tauri 事件)
   - 取消支持

2. **视频解码** (`src-tauri/src/export/decoder.rs`)
   - FFmpeg 解码原始视频
   - 按需 seek 到指定帧

3. **帧变换渲染** (`src-tauri/src/export/transform.rs`)
   - 裁剪 (Crop) 根据镜头位置
   - 缩放 (Scale) 根据 zoom 值
   - 使用 image crate 进行像素操作

4. **模板效果** (`src-tauri/src/export/templates.rs`)
   - `clean_light`: 白色背景 + 圆角 + 阴影
   - `dark_studio`: 深灰背景 + 环境光晕
   - `blur_backdrop`: 模糊背景 + 前景清晰

5. **点击波纹效果** (`src-tauri/src/export/effects.rs`)
   - 圆形扩散动画
   - 半透明叠加
   - 动画时长: 300ms

6. **重新编码**
   - H.264 编码最终帧
   - 硬件加速优先
   - 输出 `{project_dir}/exports/{timestamp}.mp4`

7. **更新命令处理**
   - `start_export`: 创建导出任务
   - `cancel_export`: 取消任务
   - `get_export_status`: 返回进度

### 验收标准
- 导出速度 >= 1.0x 实时
- 输出文件可在主流播放器播放
- 模板效果符合设计规范

---

## 阶段 5: 音频捕获 (可选增强)

### 目标
捕获系统音频和麦克风输入，与视频同步。

### 实现步骤

1. **添加依赖**
   ```toml
   cpal = "0.15"
   ```

2. **音频捕获模块** (`src-tauri/src/audio/mod.rs`)
   - 设备枚举 (麦克风列表)
   - 采样率: 48kHz
   - 格式: f32 stereo

3. **Windows WASAPI Loopback** (`src-tauri/src/audio/wasapi.rs`)
   - 系统音频捕获
   - 低延迟模式

4. **音频编码** (`src-tauri/src/audio/encoder.rs`)
   - AAC 编码
   - 比特率: 192kbps

5. **音视频同步**
   - PTS 时间戳对齐
   - 漂移校正 (目标 < 80ms)

### 输出文件
- `{project_dir}/audio.aac` - 音频轨道

### 验收标准
- 音画同步误差 < 80ms
- 无爆音或杂音

---

## 阶段 6: 前端功能完善

### 目标
完善 React 前端的交互体验和实时状态显示。

### 实现步骤

1. **实时预览播放** (`src/pages/editor.tsx`)
   - 时间轴拖动 seek
   - 播放/暂停控制
   - 定时器驱动帧更新

2. **录制状态显示** (`src/pages/setup.tsx`)
   - 录制时长计时器
   - 帧率/码率实时显示
   - 暂停/继续按钮

3. **导出进度** (`src/pages/editor.tsx`)
   - 进度条动画
   - 取消确认对话框
   - 完成后打开文件位置

4. **设置页面** (`src/pages/settings.tsx`)
   - 快捷键配置
   - 默认模板选择
   - 项目存储路径

5. **优化 Tauri 事件监听** (`src/services/tauri-bridge.ts`)
   - 录制状态事件
   - 导出进度事件
   - 错误通知

### 验收标准
- 所有交互响应 < 100ms
- 状态显示实时准确
- 无 TypeScript 类型错误

---

## 依赖总结

### Rust 依赖 (Cargo.toml)
```toml
ffmpeg-next = "7"
parking_lot = "0.12"
crossbeam-channel = "0.5"
cpal = "0.15"  # 阶段5
```

### 新建文件清单
```
src-tauri/src/
├── encoder/
│   └── mod.rs           # FFmpeg 编码器
├── capture/
│   └── session.rs       # 录制会话管理
├── events/
│   ├── mod.rs           # 事件定义
│   ├── mouse_windows.rs # Windows 鼠标钩子
│   └── storage.rs       # JSONL 存储
├── camera/
│   ├── mod.rs           # 镜头轨迹
│   ├── spring.rs        # 弹簧阻尼算法
│   └── focus.rs         # 兴趣点检测
├── export/
│   ├── mod.rs           # 导出管理
│   ├── decoder.rs       # 视频解码
│   ├── transform.rs     # 帧变换
│   ├── templates.rs     # 模板效果
│   └── effects.rs       # 点击波纹
└── audio/
    ├── mod.rs           # 音频管理
    ├── wasapi.rs        # 系统音频
    └── encoder.rs       # AAC 编码
```

---

## 实施顺序建议

1. **阶段 1** (必须) - 屏幕捕获是所有功能的基础
2. **阶段 2** (必须) - 事件捕获是镜头跟随的输入
3. **阶段 3** (必须) - 自动镜头是核心卖点
4. **阶段 4** (必须) - 导出是最终产出
5. **阶段 6** (重要) - 前端完善提升体验
6. **阶段 5** (可选) - 音频功能可后续迭代

## 风险点

1. **FFmpeg 编译**: Windows 上编译 ffmpeg-next 需要预编译库
2. **硬件加速兼容性**: 需要 fallback 到软编码
3. **跨平台**: macOS 实现需要 ScreenCaptureKit (本计划聚焦 Windows)
