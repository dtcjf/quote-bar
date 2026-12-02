# Releases

- **QuoteBar 0.2.6** — Left-clicking the tray icon while the window is open now actually closes it. 0.2.5 snapshotted visibility on mouse-down, but tray events arrive asynchronously — after the focus-loss hide had already run — so the mouse-up reopened the window. The fix records when the window hid by losing focus and suppresses the reopen for 500 ms after such a hide.
- `QuoteBar-0.2.6-macos-arm64.dmg` — macOS installer for **Apple Silicon** Macs.
- This build is **not signed or notarized**. On first launch, Control-click the app in Finder, choose **Open**, and confirm once more.
