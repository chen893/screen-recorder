# 智录屏 (Screen Recorder) 开发指南

自动生成自功能计划。最后更新: 2025-12-17

## 活跃技术栈

- **框架**: Tauri 2.0 (Rust 后端 + Web 前端)
- **后端语言**: Rust 1.75+
- **前端语言**: TypeScript 5.x
- **前端框架**: React 18 + Tailwind CSS + shadcn/ui
- **视频编码**: FFmpeg (ffmpeg-next crate) - 硬件加速 H.264
- **屏幕采集**: Windows Graphics Capture (Win), ScreenCaptureKit (macOS)
- **音频采集**: cpal (跨平台音频库)
- **GPU 渲染**: WebGPU (预览渲染)
- **测试**: Rust: cargo test; 前端: Vitest + Playwright

## 项目结构

```text
src-tauri/
├── src/
│   ├── main.rs              # Tauri 入口
│   ├── capture/             # 屏幕采集模块
│   ├── events/              # 事件采集模块 (鼠标/窗口)
│   ├── audio/               # 音频采集模块
│   ├── project/             # 工程管理模块
│   ├── camera/              # 自动镜头算法
│   ├── export/              # 导出渲染模块
│   └── commands.rs          # Tauri IPC 命令

src/                         # 前端 (React)
├── components/              # UI 组件
├── pages/                   # 页面 (home, setup, editor)
├── services/                # 服务层 (tauri-bridge, stores)
└── hooks/                   # React Hooks

tests/
├── rust/                    # Rust 测试
└── e2e/                     # Playwright E2E 测试
```

## 命令

```bash
# 开发
pnpm tauri dev

# 测试
cd src-tauri && cargo test     # Rust 测试
pnpm test                       # 前端测试
pnpm test:e2e                   # E2E 测试

# 类型检查
pnpm type-check                 # TypeScript
cd src-tauri && cargo check     # Rust

# 构建
pnpm tauri build
```

## 代码风格

- **Rust**: 遵循 rustfmt 默认配置，使用 `cargo fmt`
- **TypeScript**: 遵循 ESLint + Prettier 配置
- **文档**: 所有文档使用中文撰写

## 核心约束 (来自项目宪法)

1. **用户体验优先**: 一键成片，默认参数即可产出宣传片效果
2. **跨平台一致性**: Windows 和 macOS 功能/体验保持一致
3. **质量可验收**: 所有功能有可测量的验收标准
4. **简洁设计**: 不做 NLE，参数分档位，仅 3 个模板
5. **数据完整性**: 目录工程结构，JSONL 事件轨，崩溃恢复

## 性能目标

- 录制帧率: 60fps (无明显卡顿)
- 预览加载: ≤ 3 秒
- 导出速度: ≥ 1.0x 实时 (硬编码)
- 音画同步: ≤ 80ms 漂移

## 最近变更

- 2025-12-17: 初始计划生成，定义技术栈和项目结构

<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
