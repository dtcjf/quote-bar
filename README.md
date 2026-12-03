# QuoteBar (一瞥行情Bar)

<p align="center">
  <img src="docs/images/quote-bar-menu-ticker.png" width="364" alt="QuoteBar showing the Shanghai Composite in the macOS menu bar">
</p>

<p align="center">
  A lightweight, native macOS menu-bar ticker for China A-shares, ETFs, and indices, powered by Longbridge OpenAPI.
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a>
</p>

> [!IMPORTANT]
> QuoteBar is an unofficial client and is not affiliated with or endorsed by Longbridge. Market availability and latency depend on your Longbridge OpenAPI entitlements. Nothing in this project constitutes investment advice.

## Preview

<table>
  <tr>
    <td align="center" width="33%">
      <img src="docs/images/quote-bar-watchlist.png" alt="QuoteBar watchlist" width="260"><br>
      <strong>Watchlist</strong>
    </td>
    <td align="center" width="33%">
      <img src="docs/images/quote-bar-search.png" alt="QuoteBar security search" width="260"><br>
      <strong>Security search</strong>
    </td>
    <td align="center" width="33%">
      <img src="docs/images/quote-bar-settings.png" alt="QuoteBar display settings" width="260"><br>
      <strong>Display settings</strong>
    </td>
  </tr>
</table>

## Features

- Search and add Shanghai/Shenzhen A-shares, mainland ETFs, and A-share indices.
- Keep a locally persisted watchlist with remove and manual-refresh actions.
- Sign in through official Longbridge OAuth without embedding an App Secret or access token in the source code.
- Receive live quote subscriptions, backed by periodic snapshots for recovery and refresh.
- Choose between two menu-bar modes:
  - **Icon popover** — a native monochrome icon opens a translucent quote window.
  - **Ticker rotation** — the menu bar directly cycles through security name, price, and percentage change.
- Configure quote refresh, ticker rotation, and launch at login.
- Switch the interface between English and Simplified Chinese.
- Follow macOS light/dark appearance with China-market colors: red for gains and green for losses.
- macOS 27 Golden Gate Liquid Glass styling, with an adjustable glass density in settings.
- Use a strict WebView Content Security Policy and controlled Tauri IPC commands.

## macOS 27 Golden Gate Liquid Glass

QuoteBar 0.2.0 restyles the popover for macOS 27 Golden Gate, the restrained refinement of Liquid Glass:

- The window itself is the outer container: the old inner rounded shell is gone, and content sits directly on the system vibrancy material (window corner radius 16).
- Glass is used only where it marks a layer or a compact control: the search field is a glass capsule, search results and the settings sheet are floating glass layers, the toast is a glass capsule, icon buttons turn glassy on hover and press, and the connect button is a capsule with a glass-prominent treatment.
- The watchlist stays a flat list: hairline dividers and a flat hover fill, no glass on rows.
- Stronger diffusion, darker material edges, and a brighter top highlight; large controls are capsules, small controls are rounded rectangles.
- **Glass density** in settings (0 = clear, 100 = dense, default 50) tunes how opaque the floating glass feels; it is persisted in `settings.json` alongside the other display preferences.
- Accessibility: with `prefers-reduced-transparency` the glass becomes solid and all blur is removed; with `prefers-contrast: more`, borders and text contrast are strengthened.

> [!NOTE]
> The screenshots in `docs/images/` predate this redesign and still show the previous look.

Automated builds: every push to `main` (except `releases/**`) and manual dispatch run the **Build macOS DMG** GitHub Actions workflow, which runs the full check suite, builds the unsigned `.app` and DMG, and uploads the DMG as an artifact kept for 7 days.

### Fixed in 0.2.1

macOS 27 tray clicks: left-clicking the menu-bar icon opens the popover again instead of the context menu (tray-icon 0.24's permanently attached menu swallowed the click on macOS 27; the menu is now attached only while it is being shown). Opening from the menu or on first run also anchors the popover under the tray icon instead of centring it on screen.

### Upgraded in 0.2.2

Tauri upgraded from 2.11.5 to 2.13.0 (tray-icon 0.24.1 → 0.27.0). The 0.2.1 app-level tray-menu workaround is removed: tray-icon 0.27 now contains the upstream fix itself, so the menu is built the conventional way again and right-click presents it without app code.

### Fixed in 0.2.3

Dark mode contrast: secondary text brightened (muted white 50% → 68%), main text near-white, hairline dividers strengthened, and the red/green change colours brightened for dark backgrounds. Floating glass layers (search results, settings sheet) are more opaque in dark mode so bright desktop content no longer bleeds through. Also fixed two inverted controls in dark mode: the add button and the on-state switch track were white-on-white.

### Fixed in 0.2.4

Dark mode contrast, continued: 0.2.3 brightened the text that uses theme variables, but the base text colour itself was still near-black, so headings and other inherited text (including the connect screen title) stayed black on the dark background. The dark theme now sets the base text colour to near-white, which fixes every inherited heading and label at once. The add button icon is dark on its light fill in dark mode, and the on-state switch track is more opaque so the white knob reads.

### Fixed in 0.2.5

Settings sheet bottom was clipped: the sheet content (~580px) is taller than the 555px sheet, so the last line (the permission note under the reset button) was cut off at the window edge. The sheet is now scrollable with a hidden scrollbar, like the watchlist, so the bottom is always reachable. The menu-bar mode switch is now unmistakable: the selected card has a stronger border, a solid fill, an outer ring and a check badge in the corner — the old highlight (a near-invisible 2px ring) was too faint, especially in dark mode. Tray icon toggles properly now: left-clicking the icon while the window is open closes it (the focus-loss hide used to race the toggle and reopen it at once), and right-clicking while the menu is open dismisses it (the menu is presented manually now — the crate re-presented it on the second click).

### Fixed in 0.2.6

Left-clicking the tray icon while the window is open now actually closes it. 0.2.5 tried to snapshot visibility on mouse-down, but tray events reach the app asynchronously — by the time that handler ran, the focus-loss hide had already happened, so the snapshot read "hidden" and the mouse-up reopened the window. The fix records when the window hid by losing focus (that event is queued before the tray click events) and suppresses the reopen for 500 ms after such a hide.

### Fixed in 0.2.7

Dark-mode polish: the connect screen illustration's decorative shadow was still black-based and nearly invisible on the dark backdrop; it is now a light shadow so the illustration keeps its depth in dark mode.

### Added in 0.2.8

Batch 1 of the watchlist upgrades: clicking a watchlist row expands a detail area (open, high, low, volume, turnover; "--" when a value is missing), only one row expands at a time, and the remove button still works. Each row has hover ↑ ↓ buttons to reorder the watchlist; the order is stored and survives restart, and a new "By change" control sorts the stored list once by change percent, highest first. A status line at the top of the popover shows the market phase — trading, opening auction, pre-open, lunch break, closed, or weekend — with the next transition time (e.g. "Trading · closes 15:00"); it refreshes at least once a minute from local state with no extra network calls. Note: there is no holiday calendar, so on a market holiday the line may say "Trading" while quotes stay stale.

### Added in 0.2.9

Watchlist rows no longer reserve space for action buttons: in normal mode a row is just name and price, with the price flush to the right edge. A new Edit button in the header switches the list into edit mode, where each row shows a drag handle on the left and a red delete button on the right; drag rows to reorder (a line marks the drop position, the order is saved, and the handle also works with ArrowUp/ArrowDown on the keyboard), then tap Done to leave edit mode. The row detail view now shows volume and turnover in human-readable units (e.g. 3.2亿股, 1.23亿元), with the same 万 / 千万 / 亿 / 千亿 steps for both, and "--" when a value is missing. The old hover ↑ ↓ buttons are gone.

### Fixed in 0.2.10

Drag reorder in edit mode did nothing on macOS: HTML5 drag-and-drop never starts a drag in the app's WKWebView, so the drag is now driven by pointer events instead — press a row (handle or body, not the delete button) and drag it; the row follows the pointer, a line marks the drop position, and releasing saves the new order. Cancelling (e.g. the popover losing focus mid-drag) restores the original order. Everything else is unchanged.

## Requirements

- macOS 13 or later.
- Apple Silicon (`arm64`) for the current release build.
- A Longbridge account with the relevant OpenAPI quote entitlement.

Longbridge OpenAPI quote permissions are separate from permissions in the Longbridge app or website. If authorization succeeds but live quotes are unavailable, verify your OpenAPI entitlements on the Longbridge developer platform.

## First Run

1. Open the DMG and drag **QuoteBar** into **Applications**. On a Chinese macOS installation, the localized app name is **一瞥行情Bar**.
2. If macOS blocks an unsigned build, Control-click the app in Finder, choose **Open**, and confirm once more.
3. Open QuoteBar from the menu bar and select **Connect Longbridge**.
4. Complete OAuth authorization in your browser.
5. Search by security code or Chinese name, then add results to the watchlist.
6. Open settings to choose **Icon popover** or **Ticker rotation** mode.

The app dynamically registers an OAuth public client. Longbridge's official SDK caches and refreshes OAuth tokens. QuoteBar stores only its client ID, watchlist, and display preferences; it does not store your account password, App Secret, or plaintext access token in its own settings.

## Menu-Bar Controls

- **Left-click the icon:** show or hide the quote popover.
- **Right-click the icon:** open QuoteBar, refresh immediately, or quit; menu labels follow the selected language.
- **Ticker rotation mode:** cycle through the watchlist at the configured interval, with periodic snapshots restoring quote updates when needed.
- **Reset Longbridge authorization:** disconnect the current session and remove the client ID saved by QuoteBar. OAuth token caching remains managed by the official SDK.

## Development

Install Node.js 20+, npm, stable Rust, and the full Xcode Command Line Tools.

```bash
npm install
npm run tauri dev
```

Run the complete check suite:

```bash
npm run check
```

Or run each step independently:

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

Build the macOS application and DMG:

```bash
npm run tauri build -- --bundles app,dmg
```

## Project Structure

```text
src/                         Vite/vanilla JavaScript frontend and popover UI
src-tauri/src/               Tauri commands, Longbridge service, storage, and tray logic
src-tauri/tauri.conf.json    macOS window, CSP, and bundle configuration
docs/images/                 README screenshots
```

## Security and Distribution

- QuoteBar is read-only: it requests security lists, static information, and quote data, and does not place trades.
- The WebView uses a strict CSP; the frontend reaches native functionality only through controlled Tauri IPC commands.
- Local builds are not signed with an Apple Developer ID or notarized. Public distribution should be signed with your own Developer ID Application certificate and submitted for Apple notarization.
- Never commit Longbridge OAuth caches, account data, or access tokens.

## Technology

- Tauri 2.11
- Vite 8 and vanilla JavaScript
- Longbridge Rust SDK 4.3.3
- `tauri-plugin-autostart` 2.5

## License

Copyright © 2026 QuoteBar contributors.

This project is licensed under the [GNU General Public License v3.0 only](LICENSE) (`GPL-3.0-only`).
