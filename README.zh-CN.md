# QuoteBar（一瞥行情Bar）

<p align="center">
  <img src="docs/images/quote-bar-menu-ticker.png" width="364" alt="QuoteBar 在 macOS 菜单栏显示上证指数行情">
</p>

<p align="center">
  一款轻量、原生的 macOS 菜单栏行情工具，支持 A 股、ETF 与指数，行情由 Longbridge OpenAPI 提供。
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong>
</p>

> [!IMPORTANT]
> QuoteBar 是非官方客户端，与 Longbridge/长桥证券不存在隶属或背书关系。行情数据、可用市场与延迟以你的 Longbridge OpenAPI 权限为准。本项目不构成任何投资建议。

## 界面预览

<table>
  <tr>
    <td align="center" width="33%">
      <img src="docs/images/quote-bar-watchlist.png" alt="QuoteBar 自选列表" width="260"><br>
      <strong>自选列表</strong>
    </td>
    <td align="center" width="33%">
      <img src="docs/images/quote-bar-search.png" alt="QuoteBar 证券搜索" width="260"><br>
      <strong>证券搜索</strong>
    </td>
    <td align="center" width="33%">
      <img src="docs/images/quote-bar-settings.png" alt="QuoteBar 显示设置" width="260"><br>
      <strong>显示设置</strong>
    </td>
  </tr>
</table>

## 功能

- 搜索并添加沪深 A 股、境内 ETF 和 A 股指数。
- 自选列表本地持久化，支持删除和手动刷新。
- 通过 Longbridge 官方 OAuth 登录，无需把 App Secret 或访问令牌写进源码。
- 订阅实时行情，并通过定时快照补全、刷新或恢复数据。
- 支持两种菜单栏显示方式：
  - **图标弹窗**：菜单栏显示原生单色图标，点击后展开透明灰毛玻璃行情窗。
  - **行情轮播**：菜单栏直接轮播证券名称、最新价和涨跌幅。
- 刷新间隔、轮播间隔与开机启动均可配置。
- 中文与 English 界面可在设置中切换并持久保存。
- 自动适配 macOS 深色/浅色模式，采用 A 股红涨绿跌配色。
- WebView 启用严格的内容安全策略，前端仅通过受控的 Tauri IPC 命令访问原生功能。

## 系统要求

- macOS 13 或更高版本。
- 当前发布构建支持 Apple Silicon（`arm64`）。
- Longbridge 账户已开通对应的 OpenAPI 行情权限。

Longbridge OpenAPI 行情权限与 Longbridge App/Web 权限相互独立。如果授权成功但没有实时行情，请先在 Longbridge 开放平台确认账户已开通对应的 OpenAPI 行情权限。

## 首次使用

1. 打开 DMG，将 **QuoteBar** 拖入“应用程序”；中文 macOS 会显示本地化名称 **一瞥行情Bar**。
2. 如果 macOS 阻止未签名构建，请在 Finder 中右键应用并选择“打开”，再确认一次。
3. 点击菜单栏图标，在悬浮窗中选择“连接 Longbridge”。
4. 在浏览器中完成 OAuth 授权。
5. 输入证券代码或中文名称，将搜索结果加入自选。
6. 在设置中选择“图标弹窗”或“行情轮播”模式。

应用会动态注册 OAuth 公共客户端；OAuth 令牌由 Longbridge 官方 SDK 缓存和自动刷新。QuoteBar 自身的设置仅保存客户端 ID、自选列表和显示偏好，不保存账户密码、App Secret 或明文访问令牌。

## 菜单栏操作

- **左键点击图标**：显示或隐藏行情悬浮窗。
- **右键点击图标**：打开 QuoteBar、立即刷新或退出；菜单文案跟随应用语言。
- **行情轮播模式**：按照设置的间隔轮播全部自选，并通过定时行情快照恢复更新。
- **重置 Longbridge 授权**：断开当前会话并清除 QuoteBar 保存的客户端 ID；OAuth 令牌缓存仍由官方 SDK 管理。

## 本地开发

需要 Node.js 20+、npm、Rust stable，以及完整的 Xcode Command Line Tools。

```bash
npm install
npm run tauri dev
```

运行完整检查：

```bash
npm run check
```

也可以分别运行各项检查：

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

生成 macOS `.app` 和 DMG：

```bash
npm run tauri build -- --bundles app,dmg
```

## 项目结构

```text
src/                         Vite/原生 JavaScript 前端与菜单栏弹窗界面
src-tauri/src/               Tauri 命令、Longbridge 服务、存储与托盘逻辑
src-tauri/tauri.conf.json    macOS 窗口、CSP 与打包配置
docs/images/                 README 截图
```

## 安全与发布说明

- QuoteBar 只读取证券清单、静态信息和行情数据，不实现交易委托。
- WebView 启用严格 CSP；前端仅通过受控的 Tauri IPC 命令访问原生功能。
- 当前本地构建未使用 Apple Developer ID 签名，也未公证。面向公众分发时，应使用自己的 Developer ID Application 证书签名并提交 Apple notarization。
- 请勿把 Longbridge OAuth 缓存、账户信息或访问令牌提交到版本库。

## 技术栈

- Tauri 2.11
- Vite 8 + 原生 JavaScript
- Longbridge Rust SDK 4.3.3
- `tauri-plugin-autostart` 2.5

## 开源许可证

Copyright © 2026 QuoteBar contributors.

本项目采用 [GNU General Public License v3.0 only](LICENSE)（`GPL-3.0-only`）开源许可证。
