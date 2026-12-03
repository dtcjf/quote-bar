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
- macOS 27 Golden Gate 液态玻璃外观，玻璃浓度可在设置中调节。
- WebView 启用严格的内容安全策略，前端仅通过受控的 Tauri IPC 命令访问原生功能。

## macOS 27 Golden Gate 液态玻璃

QuoteBar 0.2.0 按 macOS 27 Golden Gate（Liquid Glass 的克制版细化）重做了悬浮窗外观：

- 窗口本身就是外层容器：去掉了原来的内层圆角外壳，内容直接落在系统 vibrancy 材质上（窗口圆角 16）。
- 玻璃只用在浮动层和紧凑控件上：搜索框是玻璃胶囊，搜索结果下拉与设置面板是玻璃浮层，Toast 是玻璃胶囊，图标按钮在悬停/按压时呈现玻璃态，连接按钮改为胶囊形并做 glass-prominent 处理。
- 自选列表保持扁平：只有细分隔线与扁平悬停填充，行上不加玻璃。
- 更强的漫射、更暗的材质边缘、更亮的顶部高光；大控件用胶囊形，小控件用圆角矩形。
- 设置里新增**玻璃浓度**（0 = 通透，100 = 浓，默认 50），调节浮层与控件的通透度，随其他显示偏好一起保存在 `settings.json` 中。
- 无障碍：系统开启“减少透明度”时玻璃改为实色填充并去掉模糊；开启“增强对比度”时加粗边框与文字对比。

> [!NOTE]
> `docs/images/` 中的截图是改版前的外观，尚未更新。

自动构建：每次推送到 `main`（`releases/**` 除外）与手动触发都会运行 **Build macOS DMG** GitHub Actions 工作流，跑完整检查、构建未签名的 `.app` 与 DMG，并把 DMG 作为 artifact 上传、保留 7 天。

### 0.2.1 修复

macOS 27 托盘点击：左键点菜单栏图标恢复打开弹窗（tray-icon 0.24 常驻挂载的菜单在 macOS 27 上吞掉了左键点击；现在菜单只在展示时才挂载）。从菜单里点“打开”或首次运行时，弹窗也会锚定在托盘图标正下方，不再跑到屏幕中间。

### 0.2.2 升级

Tauri 从 2.11.5 升级到 2.13.0（tray-icon 0.24.1 → 0.27.0）。0.2.1 里的应用层托盘菜单 workaround 已删除：tray-icon 0.27 自带了上游的修复，菜单恢复常规写法，右键由库自己弹出，不再需要应用层代码。

### 0.2.3 修复

深色模式对比度：次要文字提亮（50% 白 → 68%），主文字接近纯白，分隔线加粗，涨跌红绿在深底上加亮；浮层玻璃（搜索结果、设置面板）在深色下更不透明，亮色桌面不再透进来影响文字。另修了深色下两个反白的控件：添加按钮与开关打开态之前是白底白字。

### 0.2.4 修复

深色模式对比度续修：0.2.3 只提亮了用主题变量的文字，但基础文字颜色本身还是接近黑色，所以标题等继承文字（包括连接页那句“把关注的行情，放到菜单栏”）在深底上仍是黑色。现在深色主题把基础文字颜色设为接近纯白，所有继承的标题和标签一次修好。深色下添加按钮的加号改为深色（浅底上才看得清），开关打开态的轨道也更不透明，白圆点能看清了。

### 0.2.5 修复

设置面板底部被截断：面板内容（约 580px）比 555px 的面板高，最后一行（重置按钮下面的权限说明）被窗口底边切掉了。现在面板可以滚动（滚动条隐藏，和自选列表一样），底部内容总能滑到。菜单栏模式切换的高亮也改明显了：选中的卡片边框更粗、底色更实、外面多一圈描边，右上角还有个对勾标记——之前那圈几乎看不见的描边在深色下尤其难分辨。 状态栏图标的开关也改对了：窗口开着时再左键点图标会关掉窗口（之前失去焦点的隐藏和切换撞在一起，关完马上又弹出来）；右键菜单开着时再右键点图标会收起菜单（现在菜单是手动弹出的，之前库会在第二次右键时立刻再弹一次）。

### 0.2.6 修复

左键点图标关窗口这次是真修了。0.2.5 的办法是在按下时记一下窗口是不是开着，但托盘事件是异步送到的，等那个处理跑起来时，窗口早就因为失去焦点藏起来了，快照读到的是“已隐藏”，抬起就又把它打开了。这次改成记窗口因失去焦点藏起来的时间（这个事件排在托盘点击事件前面，一定先到），藏起后 500 毫秒内的抬起不再重新打开。

### 0.2.7 修复

深色细节：连接页插画的装饰阴影还是黑色的，在深色底上几乎看不见，现改成浅色阴影，插画在深色下也有立体感。

### 0.2.8 新增

第一批自选升级：点自选行展开详情（今开、最高、最低、成交量、成交额，缺数据时显示“--”），一次只展开一行，移除按钮照常用。每行悬停时出现 ↑ ↓ 按钮可以调顺序，顺序会保存下来，重启还在；标题旁边多了“按涨跌幅”按钮，点一下按涨跌幅从高到低排一次。弹窗顶上多了开盘状态行——交易中、集合竞价、未开盘、午休、已收盘、周末休市，旁边带下个时间点（比如“交易中 · 15:00 收盘”），至少每分钟刷新一次，只读本地状态，不多发网络请求。注意：没有节假日日历，节假日那天状态行可能显示“交易中”，但行情不会更新。

### 0.2.9 新增

自选行不再预留操作按钮的位置：平时只显示名字和价格，价格贴着行右边缘；标题旁多了“编辑”按钮，点进去每行左边出现拖动手柄、右边出现红色删除按钮，拖动就能调顺序（拖动时有横线标出落点位置，顺序会保存下来；手柄聚焦后按上下方向键也能调），点“完成”退出编辑。详情里的成交量和成交额改成人类可读单位（比如 3.2亿股、1.23亿元），万 / 千万 / 亿 / 千亿四档，缺数据仍显示“--”。原来悬停出现的 ↑ ↓ 按钮取消了。

### 0.2.10 修复

编辑态拖动排序在 Mac 上没反应：HTML5 拖放压根不会在这个 WKWebView 里启动拖动，改成指针事件驱动——按住一行（手柄或行身，删除按钮除外）直接拖，被拖的行跟着指针走，横线标出落点，松手就保存新顺序；中途取消（比如拖动时弹窗失去焦点）会恢复原来的顺序。其他功能不变。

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
