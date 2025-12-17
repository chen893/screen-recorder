# 快速启动指南：智录屏

**分支**: `001-auto-camera-recorder` | **日期**: 2025-12-17

## 概述

本指南帮助开发者快速搭建智录屏项目的开发环境并运行首次构建。

---

## 环境要求

### 系统要求

| 平台 | 最低版本 |
|------|----------|
| Windows | Windows 10 1903+ (Build 18362) |
| macOS | macOS 12.3+ (Monterey) |

### 开发工具

| 工具 | 版本 | 用途 |
|------|------|------|
| Rust | 1.75+ | 后端核心 |
| Node.js | 20 LTS | 前端构建 |
| pnpm | 8.x | 包管理器 |

### 平台特定依赖

**Windows**:
- Visual Studio 2022 Build Tools (含 C++ 工具链)
- Windows SDK 10.0.22000+

**macOS**:
- Xcode Command Line Tools
- Xcode 14+ (完整版，用于签名和打包)

### 可选依赖

| 工具 | 版本 | 用途 |
|------|------|------|
| FFmpeg | 6.x | 视频编码（开发时系统安装；发布时静态链接） |

---

## 安装步骤

### 1. 安装 Rust

```bash
# 所有平台
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 验证
rustc --version  # 应显示 1.75.0 或更高
```

### 2. 安装 Node.js 和 pnpm

```bash
# 使用 nvm（推荐）
nvm install 20
nvm use 20

# 安装 pnpm
corepack enable
corepack prepare pnpm@latest --activate

# 验证
node --version   # 应显示 v20.x
pnpm --version   # 应显示 8.x 或更高
```

### 3. 安装 Tauri CLI

```bash
cargo install tauri-cli
```

### 4. 安装 FFmpeg（开发环境）

**Windows** (使用 Chocolatey):
```powershell
choco install ffmpeg
```

**macOS** (使用 Homebrew):
```bash
brew install ffmpeg
```

### 5. 克隆项目并安装依赖

```bash
# 克隆仓库
git clone <repository-url>
cd screen-recorder

# 安装前端依赖
pnpm install

# Rust 依赖会在首次构建时自动安装
```

---

## 项目结构

```
screen-recorder/
├── src/                     # 前端源码 (React)
├── src-tauri/               # Rust 后端源码
│   ├── src/
│   │   ├── main.rs
│   │   ├── capture/         # 屏幕采集
│   │   ├── events/          # 事件采集
│   │   ├── audio/           # 音频采集
│   │   ├── camera/          # 镜头算法
│   │   ├── export/          # 导出渲染
│   │   ├── project/         # 工程管理
│   │   └── commands.rs      # IPC 命令
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/                   # 测试
├── specs/                   # 规格文档
├── package.json
└── pnpm-lock.yaml
```

---

## 开发命令

### 启动开发服务器

```bash
# 启动 Tauri 开发模式（前端热重载 + Rust 增量编译）
pnpm tauri dev
```

首次启动可能需要几分钟编译 Rust 依赖。

### 运行测试

```bash
# Rust 单元测试
cd src-tauri && cargo test

# 前端单元测试
pnpm test

# E2E 测试
pnpm test:e2e
```

### 类型检查

```bash
# 前端 TypeScript
pnpm type-check

# Rust
cd src-tauri && cargo check
```

### 代码格式化

```bash
# 前端
pnpm format

# Rust
cd src-tauri && cargo fmt
```

### 构建发布版本

```bash
# 构建安装包
pnpm tauri build
```

输出位置:
- Windows: `src-tauri/target/release/bundle/msi/`
- macOS: `src-tauri/target/release/bundle/dmg/`

---

## 平台特定配置

### macOS 权限

开发时需要在 `tauri.conf.json` 中配置权限描述：

```json
{
  "bundle": {
    "macOS": {
      "entitlements": "./entitlements.plist",
      "infoPlist": {
        "NSScreenCaptureUsageDescription": "智录屏需要屏幕录制权限来录制您选择的窗口。",
        "NSMicrophoneUsageDescription": "智录屏需要麦克风权限来录制您的语音解说。",
        "NSAppleEventsUsageDescription": "智录屏需要此权限来检测输入事件。"
      }
    }
  }
}
```

**entitlements.plist**:
```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "...">
<plist version="1.0">
<dict>
    <key>com.apple.security.device.audio-input</key>
    <true/>
</dict>
</plist>
```

### Windows 签名

发布时需要代码签名证书。开发时可跳过：

```bash
# 跳过签名的开发构建
pnpm tauri build -- --no-bundle
```

---

## 常见问题

### Q: Rust 编译失败，找不到 FFmpeg

**A**: 确保 FFmpeg 已安装且在 PATH 中：
```bash
ffmpeg -version
```

如果使用静态链接（推荐发布版本），设置环境变量：
```bash
export FFMPEG_DIR=/path/to/ffmpeg
```

### Q: macOS 屏幕录制权限问题

**A**: 开发时，终端或 IDE 需要屏幕录制权限。前往 系统设置 > 隐私与安全性 > 屏幕录制，添加您的终端应用。

### Q: Windows 构建缺少 Visual Studio

**A**: 安装 Visual Studio 2022 Build Tools：
```powershell
winget install Microsoft.VisualStudio.2022.BuildTools
```
安装时选择 "C++ build tools" 工作负载。

### Q: `pnpm tauri dev` 首次启动很慢

**A**: 正常，首次需要编译所有 Rust 依赖（~5 分钟）。后续启动使用增量编译，通常在 5-10 秒内完成。

---

## 下一步

1. 阅读 [技术研究报告](./research.md) 了解技术选型
2. 阅读 [数据模型](./data-model.md) 了解核心数据结构
3. 阅读 [IPC 契约](./contracts/tauri-ipc.md) 了解前后端接口
4. 运行 `/speckit.tasks` 生成任务列表，开始开发

---

## 有用的资源

- [Tauri 文档](https://v2.tauri.app/)
- [Tauri + React 模板](https://github.com/tauri-apps/tauri/tree/dev/examples/api)
- [FFmpeg Rust 绑定 (ffmpeg-next)](https://docs.rs/ffmpeg-next)
- [shadcn/ui 组件库](https://ui.shadcn.com/)
- [Windows Graphics Capture API](https://docs.microsoft.com/en-us/uwp/api/windows.graphics.capture)
- [ScreenCaptureKit (macOS)](https://developer.apple.com/documentation/screencapturekit)
