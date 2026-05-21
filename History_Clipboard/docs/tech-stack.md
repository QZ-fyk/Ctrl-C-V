# Ctrl C & V — 技术选型方案

> 版本: 1.0 | 状态: 待确认 | 更新: 2026-05-21

---

## 1. 总览

| 层 | 技术 | 版本要求 |
|---|------|----------|
| 桌面框架 | Tauri | 2.x (stable) |
| 后端语言 | Rust | 1.78+ (stable) |
| 前端框架 | React | 18.x |
| 类型系统 | TypeScript | 5.x |
| 构建工具 | Vite | 5.x |
| 数据层 | SQLite (rusqlite) | 0.31+ |
| Windows API | windows-rs | 0.58+ |
| 打包 | Tauri bundler (NSIS) | 内置 |

## 2. Rust 后端依赖

### 核心 crates

```toml
[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-window-state = "2"      # 窗口位置/尺寸记忆
tauri-plugin-global-shortcut = "2"   # 全局热键 Ctrl+Shift+V
rusqlite = { version = "0.31", features = ["bundled", "fts5"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sha2 = "0.10"                        # 内容哈希去重
chrono = "0.4"                       # 时间戳处理
image = "0.25"                       # 图片缩略图生成
base64 = "0.22"                      # 缩略图 Base64 编码（传给前端）

[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = [
    "Win32_System_DataExchange",     # 剪贴板 API
    "Win32_System_Ole",              # 富文本格式
    "Win32_UI_WindowsAndMessaging",  # 隐藏消息窗口
    "Win32_UI_Input_KeyboardAndMouse", # 全局热键 RegisterHotKey
    "Win32_Graphics_Gdi",            # 位图处理
]}
```

### Tauri 插件

| 插件 | 用途 |
|------|------|
| `tauri-plugin-window-state` | 保存/恢复窗口大小和位置 |
| `tauri-plugin-global-shortcut` | 注册 Ctrl+Shift+V 全局热键 |
| `tauri-plugin-shell` | 启动时自动最小化到托盘、开机自启 |

### Tauri Commands（Rust → 前端 API）

```rust
#[tauri::command] fn get_items(search: Option<String>) -> Vec<ClipItem>
#[tauri::command] fn restore_clipboard(id: i64) -> Result<(), String>
#[tauri::command] fn toggle_pin(id: i64, pinned: bool)
#[tauri::command] fn delete_item(id: i64)
#[tauri::command] fn get_settings() -> AppSettings
#[tauri::command] fn update_settings(settings: AppSettings)
```

## 3. 前端依赖

```json
{
  "dependencies": {
    "react": "^18.3",
    "react-dom": "^18.3",
    "@tauri-apps/api": "^2",
    "@tauri-apps/plugin-global-shortcut": "^2",
    "@tauri-apps/plugin-window-state": "^2",
    "@tanstack/react-virtual": "^3",    // 虚拟滚动
    "zustand": "^5"                      // 轻量状态管理
  },
  "devDependencies": {
    "typescript": "^5.5",
    "vite": "^5",
    "@vitejs/plugin-react": "^4",
    "@types/react": "^18.3",
    "@types/react-dom": "^18.3"
  }
}
```

### 为什么选 Zustand 而不是 Redux / Context

- Zustand ~2KB，API 极简，无 Provider 包裹
- 剪贴板状态简单（items 列表 + search + settings），不需要 Redux 的中间件生态
- 不需要 React Context 的嵌套和重渲染问题

### 为什么不用 Tailwind CSS

- 采用**纯 CSS Modules**：项目 UI 简单（5 个组件），不需要 2MB+ 的 Tailwind
- 直接定义 CSS 变量实现配色 Token，更轻量
- 避免额外的 PostCSS 配置和编译时间

### 为什么选 @tanstack/react-virtual 而不是其他

- 生态最成熟的虚拟滚动方案，支持动态行高
- 对混合内容卡片（文本/图片不同高度）友好
- 纯逻辑层，不耦合 UI

## 4. 配色与设计 Token

定义在 `src/styles/tokens.css`：

```css
:root {
  --color-bg:       #FFFFFF;
  --color-surface:  #F8F9FA;
  --color-primary:  #4A90D9;
  --color-primary-hover: #3A7BC8;
  --color-text:     #333333;
  --color-text-secondary: #888888;
  --color-border:   #E8E8E8;
  --color-danger:   #E74C3C;
  --radius-sm:      6px;
  --radius-md:      10px;
  --shadow-card:    0 1px 4px rgba(0,0,0,0.06);
  --font-size-sm:   12px;
  --font-size-base: 14px;
  --font-size-lg:   16px;
}
```

## 5. 项目目录结构 (规划)

```
src-tauri/                    # Rust 后端
├── Cargo.toml
├── tauri.conf.json
├── capabilities/
│   └── default.json
├── icons/
└── src/
    ├── main.rs               # Tauri 入口，setup hook
    ├── lib.rs                 # Tauri commands 注册
    ├── db.rs                  # SQLite 初始化、CRUD
    ├── clipboard.rs           # 剪贴板监听器（hidden window）
    ├── formats.rs             # 内容格式提取（文本/HTML/DIB）
    └── cleanup.rs             # 过期清理定时任务

src/                          # React 前端
├── main.tsx                  # React 入口
├── App.tsx                   # 主布局
├── styles/
│   └── tokens.css            # CSS 变量 & 全局样式
├── store/
│   └── useStore.ts           # Zustand store
├── components/
│   ├── SearchBar/
│   │   ├── SearchBar.tsx
│   │   └── SearchBar.module.css
│   ├── ClipCard/
│   │   ├── ClipCard.tsx
│   │   └── ClipCard.module.css
│   ├── CardList/
│   │   ├── CardList.tsx
│   │   └── CardList.module.css
│   ├── SettingsBar/
│   │   ├── SettingsBar.tsx
│   │   └── SettingsBar.module.css
│   └── ConfirmDialog/
│       ├── ConfirmDialog.tsx
│       └── ConfirmDialog.module.css
└── types/
    └── index.ts              # TypeScript 类型定义
```

## 6. 与需求文档的对照

| 需求 ID | 技术实现 |
|----------|----------|
| REQ-1.1.1 | `clipboard.rs` → hidden HWND + `AddClipboardFormatListener` |
| REQ-1.1.3 | `sha2::Sha256` 前 8 字节比对 |
| REQ-1.1.4 | `AtomicBool` 抑制标志（Rust 端） |
| REQ-1.2.1 | `rusqlite` + FTS5 |
| REQ-1.2.5 | `image` crate resize → 200x200 thumbnail |
| REQ-1.3.4 | `cleanup.rs` → `tokio::time::interval` 每 10 分钟 |
| REQ-1.4.1 | `clipboard.rs` → `SetClipboardData` |
| REQ-1.5.1 | FTS5 `MATCH` 查询 |
| REQ-1.6.3 | Tauri `TrayIconBuilder` |
| REQ-1.6.4 | `tauri-plugin-global-shortcut` |
| REQ-1.6.8 | `@tanstack/react-virtual` |
