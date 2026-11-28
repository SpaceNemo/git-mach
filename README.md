<div align="center">
  <img src="./assets/gitmach-logo.svg" alt="GitMach Logo" width="76" height="76" />
  <h1>GitMach</h1>
  <p>面向大仓库与高密度工作流的高性能 Git 桌面客户端</p>
  <p>
    <strong>简体中文</strong>
    &nbsp;|&nbsp;
    <a href="./README.en.md">English</a>
    &nbsp;|&nbsp;
    <a href="https://spacenemo.github.io/git-mach/">在线项目宣传页</a>
    &nbsp;|&nbsp;
    <a href="https://github.com/SpaceNemo/git-mach/releases">下载发行版</a>
  </p>
  <p>
    <a href="./LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-blue.svg" alt="License: GPL v3" /></a>
    <img src="https://img.shields.io/badge/Tauri-2.0-amber.svg" alt="Tauri 2.0" />
    <img src="https://img.shields.io/badge/Rust-Native%20Engine-orange.svg" alt="Rust" />
    <img src="https://img.shields.io/badge/Vue-3-42b883.svg" alt="Vue 3" />
  </p>
</div>

---

## 项目介绍

**GitMach** 是一款基于 **Tauri 2.0** 与 **Rust** 构建的高性能 Git 桌面客户端。针对中大型代码仓库日常开发中的状态刷新卡顿、超大文件 Diff 崩溃、多提交拣选顺序混乱以及合并冲突定位困难等痛点，GitMach 通过原生后台引擎、虚拟滚动和 Web Worker 异步解析重构了从工作区提交到历史拓扑回溯的全流程体验，兼顾轻量化安装包体积与高密度专业工程效率。

> 欢迎访问 [**GitMach 在线项目宣传页**](https://spacenemo.github.io/git-mach/)（[本地页面](./docs/index.html)），在浏览器中交互体验提交拓扑图谱、双栏 Diff、批量 Cherry-pick 预检及 6 套主题实时切换。

---

## 核心特性

### 1. 高效率工作区与可靠提交
- **多选与精细暂存**：支持 `Ctrl+单击` 多选与 `Ctrl+A` 全选文件批量暂存、取消暂存或丢弃变更；支持代码块（Hunk）级单独暂存与回退，以及右键快速追加 `.gitignore` 规则和在资源管理器中打开。
- **Changelist 变更集与单框提交**：支持自定义分组管理工作区文件并按组提交；提供统一单输入框提交区、**绕过提交钩子（`--no-verify`）**开关、提交进度条反馈以及可复制内容的 Git 错误弹窗。

### 2. 大文件内存映射与二进制保护
- **超阈值安全拦截**：自动识别超出大小阈值的超大文本与二进制资产，防止界面阻塞。
- **64 KB 滑动窗口预览**：基于 `memmap2` 按 64 KB 内存映射分块按需读取文件片段，支持大图像零拷贝预览与二进制文件逻辑编辑锁防误覆盖。

### 3. Web Worker 异步 Diff 引擎
- **双模式对比**：内置 Web Worker 异步解析差异并实现词级行内高亮，支持**统一视图（Unified）**与**双栏对比视图（Split）**自由切换。

### 4. 提交历史图谱与分支检索
- **连续轨道拓扑图**：支持 150 条滑动分页流式加载与动态轨道间距自适应，支持查看所有分支、当前分支或指定分支历史，点击本地/远程分支即可在图谱中精准定位。
- **左侧分支快速筛选**：顶部内置搜索框，实时过滤本地分支与远程分支。
- **完整提交右键菜单**：覆盖创建分支/标签/补丁、Revert、Reset、检出、修改提交信息、Cherry-pick、合并、变基、复制 SHA/提交信息及历史对比等高频操作。

### 5. 批量 Cherry-pick 拓扑编排
- 支持 `Ctrl`、`Shift` 或鼠标框选多条非连续提交；自动执行**祖先优先拓扑排序**、跨提交连续性跳跃检测、基于 `patch-id` 的已合入变更预校验，并在遇冲突时暂停等待解决、支持恢复或一键整批回滚。

### 6. 进阶 Git 工作流与仓库管理
- **交互式 Rebase & 三向冲突工作台**：支持可视化的 `pick` / `reword` / `squash` / `fixup` / `drop` 调整与拖拽重排；提供工作区右键与三向合并台快速选择「使用我的版本 (Ours)」、「使用他人版本 (Theirs)」、标记已解决/未解决。
- **仓库生命周期管理**：集成克隆（支持浅克隆与稀疏检出）、添加已有仓库、创建本地仓库与仓库历史记录；支持自定义右键菜单（打开、资源管理器打开、置顶、重命名、移除）及启动自动恢复上次工作现场与顶部仓库标签页。
- **扩展视图**：内置贮藏区（Stash）、引用日志（Reflog）、子模块（Submodule）与 Git LFS 管理以及远端名称/地址编辑。

---

## 内置主题预设

GitMach 内置 6 套原研深浅色主题，支持跟随操作系统外观模式自动切换：

| 主题名称 | 模式 | 色彩风格 |
| :--- | :---: | :--- |
| **石墨引擎 (Obsidian Mach)** | 深色 | 航空炭黑与信号琥珀（默认） |
| **极昼工作室 (Daylight Studio)** | 浅色 | 冷洁纸白与钴蓝钢印 |
| **深海雷达 (Abyssal Teal)** | 深色 | 深海板岩与雷达青碧 |
| **京都宣纸 (Warm Parchment)** | 浅色 | 护眼暖宣与陶土朱棕 |
| **北欧霜雪 (Nordic Slate)** | 深色 | 冷灰岩板与冰川天蓝 |
| **翠微终端 (Emerald Carbon)** | 深色 | 极客深碳与信号翠绿 |

---

## 技术栈

- **桌面框架**：Tauri 2.0
- **后端与 Git 引擎**：Rust、git2 (libgit2)、Git CLI、Tokio、Rayon、memmap2、notify、serde、thiserror、encoding_rs
- **前端框架**：Vue 3、TypeScript、Pinia、Vite
- **界面与性能**：Tailwind CSS v4、lucide-vue-next、@tanstack/vue-virtual、Web Worker
- **图标与打包**：pnpm、@resvg/resvg-js、NSIS（简体中文 Windows 安装向导）

---

## 使用命令

### 环境要求

- Node.js
- pnpm
- Rust（`rustc` / `cargo`）
- Git（已加入系统 `PATH`）

### 安装依赖

```bash
pnpm install
```

### 启动开发调试

```bash
# 启动完整 Tauri 桌面应用（前后端热更新）
pnpm tauri dev

# 仅启动前端 Vite 开发服务
pnpm dev
```

### 构建与测试

```bash
# 前端 TypeScript 类型检查与 Vite 生产构建
pnpm build

# 运行 Rust 后端单元测试
cd src-tauri && cargo test
```

### 图标生成与打包发布

```bash
# 从 assets/gitmach-logo.svg 重新生成全套应用、安装及卸载程序图标
pnpm gen:icons

# 构建 Release 版本并生成简体中文 Windows NSIS 安装包
pnpm tauri build
```

打包产物位于：`src-tauri/target/release/bundle/nsis/GitMach_1.0.0_x64-setup.exe`

---

## 常用快捷键

| 快捷键 | 功能 |
| :--- | :--- |
| `Ctrl + K` | 打开全局命令面板 |
| `Ctrl + 1` | 切换到工作区与提交视图 |
| `Ctrl + 2` | 切换到提交历史与图谱视图 |
| `Ctrl + Enter` | 执行提交（在提交输入框聚焦时） |
| `Ctrl + ,` | 打开设置中心 |
| `F5` | 刷新当前仓库状态 |

---

## 开源协议与版权

本项目采用 **GNU General Public License v3.0 (GPL-3.0)** 协议开源，完整条款请参阅 [LICENSE](./LICENSE)。

- **版权声明**：`Copyright (C) 2026 caolulu`
- **作者**：[SpaceNemo](https://github.com/SpaceNemo)（`caoluluu@163.com`）

根据 GPL-3.0 协议条款，您可以自由使用、复制、修改和分发本软件；如果您基于本项目进行了修改并对外分发，则衍生版本也必须同样以 GPL-3.0 协议开源，并保留原始版权声明。
