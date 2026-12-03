# Releases

- **QuoteBar 0.2.10** — Drag reorder in edit mode now works on macOS: HTML5 drag-and-drop never starts a drag in the app's WKWebView, so dragging is driven by pointer events instead — press a row and drag it, the row follows the pointer with a line marking the drop position, and releasing saves the new order. Everything else is unchanged from 0.2.9.
- `QuoteBar-0.2.10-macos-arm64.dmg` — macOS installer for **Apple Silicon** Macs.
- **QuoteBar 0.2.9** — Watchlist rows no longer reserve space for action buttons: in normal mode a row is just name and price, with the price flush to the right edge. A new Edit button in the header switches the list into edit mode, where each row shows a drag handle on the left and a red delete button on the right; drag rows to reorder (the order is saved). Row details now show volume and turnover in human-readable units (e.g. 3.2亿股, 1.23亿元). The old hover ↑ ↓ buttons are gone.
- `QuoteBar-0.2.9-macos-arm64.dmg` — macOS installer for **Apple Silicon** Macs.
- This build is **not signed or notarized**. On first launch, Control-click the app in Finder, choose **Open**, and confirm once more.
