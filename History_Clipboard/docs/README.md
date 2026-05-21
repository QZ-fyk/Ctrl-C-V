# Ctrl C & V — 开发总览

## 项目简介

**Ctrl C & V** 是一个 Windows 桌面剪贴板管理工具。后台静默监控系统剪贴板变化，自动记录用户复制的文本（纯文本/富文本）和图片，提供搜索、回溯、再次粘贴等功能。完全本地存储，零网络通信。

## 核心功能

- 实时监听 Windows 剪贴板，自动捕获文本和图片
- 历史记录卡片式展示，支持置顶、删除、过期自动清理
- 一键恢复内容到剪贴板
- 全文模糊搜索（FTS5）
- 系统托盘常驻 + 全局热键（Ctrl+Shift+V）呼出

## 项目结构

```
History_Clipboard/
├── docs/                    # 标准文档
│   ├── README.md            # 本文件 — 开发总览与文档索引
│   ├── requirements.md      # 正式需求规格（P0/P1/P2）
│   ├── tech-stack.md        # [待完成] 技术选型方案
│   ├── design-spec.md       # [待完成] UI/UX 设计规范
│   └── dev-plan.md          # [待完成] 分步开发计划
├── devlog/                  # 开发日志
│   ├── TODO.md              # 待办事项清单
│   └── CHANGELOG.md         # 变更日志
├── src/                     # [待创建] 源代码
├── CLAUDE.md                # AI 助手项目指引
└── README.md                # [待创建] 项目主 README（面向用户）
```

## 标准文档索引

| 文档 | 状态 | 说明 |
|------|------|------|
| [requirements.md](requirements.md) | ✅ 已完成 | 正式需求规格，含优先级和约束 |
| [tech-stack.md](tech-stack.md) | ⬜ 待完成 | 技术选型对比与最终方案 |
| [design-spec.md](design-spec.md) | ⬜ 待完成 | UI 配色、组件规范、交互定义 |
| [dev-plan.md](dev-plan.md) | ⬜ 待完成 | 分阶段执行计划与里程碑 |

## 开发阶段

| 阶段 | 内容 | 状态 |
|------|------|------|
| 0 | 项目初始化与文档搭建 | 🔄 进行中 |
| 1 | 技术选型决策 | ⬜ 待开始 |
| 2 | UI/UX 设计规范 | ⬜ 待开始 |
| 3 | 开发环境与项目脚手架 | ⬜ 待开始 |
| 4 | 剪贴板监听模块 | ⬜ 待开始 |
| 5 | 数据存储模块 | ⬜ 待开始 |
| 6 | 前端 UI 组件 | ⬜ 待开始 |
| 7 | 搜索与粘贴功能 | ⬜ 待开始 |
| 8 | 系统托盘与全局热键 | ⬜ 待开始 |
| 9 | 打包与分发 | ⬜ 待开始 |

## 技术栈（初定）

Tauri 2.x + React + TypeScript + Rust + SQLite

最终方案待 [tech-stack.md](tech-stack.md) 确认。
