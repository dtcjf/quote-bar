import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';
import { formatMarketTime, formatMoney, formatPercent, formatPrice, formatTime, formatVolume, kindLabel, tone } from './formatters.js';

const $ = (selector) => document.querySelector(selector);
const elements = {
  toolbarSearch: $('#toolbarSearch'), connectCard: $('#connectCard'), marketPanel: $('#marketPanel'),
  connectButton: $('#connectButton'), connectHint: $('#connectHint'), searchInput: $('#searchInput'),
  searchSpinner: $('#searchSpinner'), searchResults: $('#searchResults'), watchlist: $('#watchlist'),
  watchCount: $('#watchCount'), emptyState: $('#emptyState'), liveDot: $('#liveDot'),
  marketStatusLine: $('#marketStatusLine'), sortByChangeButton: $('#sortByChange'), editButton: $('#editButton'),
  footerText: $('#footerText'), settingsSheet: $('#settingsSheet'), settingsBackdrop: $('#settingsBackdrop'),
  refreshSelect: $('#refreshSelect'), rotateSelect: $('#rotateSelect'), autostartToggle: $('#autostartToggle'),
  languageSelect: $('#languageSelect'), glassDensitySlider: $('#glassDensitySlider'), modePicker: $('#modePicker'), toast: $('#toast'),
};

const I18N = {
  zh: {
    text: {
      connectTitle: '把关注的行情，放到菜单栏',
      connectDescription: '一次授权后即可搜索 A 股、ETF 与沪深指数。应用只申请行情连接，OAuth 令牌由官方 SDK 管理。',
      watchlistTitle: '我的自选', emptyTitle: '添加第一只自选', emptyDescription: '在上方搜索 A 股、ETF 或指数',
      sortByChange: '按涨跌幅',
      settingsTitle: '显示设置', modeLabel: '菜单栏模式', popoverModeTitle: '图标弹窗', popoverModeHint: '点击图标查看全部',
      tickerPreview: '茅台 1420.00', tickerModeTitle: '行情轮播', tickerModeHint: '菜单栏直接显示',
      refreshLabel: '行情刷新', refreshHint: '定时补全实时推送', rotateLabel: '轮播间隔', rotateHint: '切换菜单栏证券',
      autostartLabel: '登录时启动', autostartHint: '静默驻留菜单栏', languageLabel: '语言', languageHint: '界面显示语言',
      glassDensityLabel: '玻璃浓度', glassDensityHint: '从通透到浓，调节浮层与控件的通透度', glassDensityClear: '通透', glassDensityDense: '浓',
      resetAuthButton: '重置 Longbridge 授权', permissionNote: '行情权限与 Longbridge App/Web 权限独立；实际数据以账户的 OpenAPI 行情权限为准。',
      quitButton: '退出应用',
    },
    documentTitle: '一瞥行情Bar', searchPlaceholder: '搜索代码或名称', searchAria: '搜索 A 股、ETF 或指数',
    refreshAction: '立即刷新', settingsAction: '设置', closeSettings: '关闭设置', connectButton: '连接 Longbridge',
    connectingButton: '正在连接…', authorizingButton: '等待浏览器授权…', operationFailed: '操作失败',
    statusDisconnected: '尚未连接 Longbridge', statusConnecting: '正在连接 Longbridge', statusAuthorizing: '等待浏览器授权',
    liveReady: '实时推送 · 搜索已就绪', liveCatalog: '实时推送 · 正在加载证券清单', liveUpdated: '实时推送 · 更新于',
    connectHint: '点击后将在系统浏览器打开安全授权页', authorizeHint: '授权完成后此窗口会自动恢复',
    noSearchResults: '没有找到符合条件的 A 股、ETF 或指数', addWatch: '添加自选', removeWatch: '移除自选', refreshed: '行情已刷新',
    sortByChangeAction: '按涨跌幅排序', editAction: '编辑', doneAction: '完成', dragHandle: '拖动排序', toggleDetails: '点击查看详情',
    detailOpen: '今开', detailHigh: '最高', detailLow: '最低', detailVolume: '成交量', detailTurnover: '成交额',
    itemCount: (count) => `${count} 个`, seconds: (value) => `${value} 秒`, languageName: '中文',
  },
  en: {
    text: {
      connectTitle: 'Quotes, right in your menu bar',
      connectDescription: 'Authorize once to search mainland A shares, ETFs, and indices. OAuth tokens are managed by the official SDK.',
      watchlistTitle: 'Watchlist', emptyTitle: 'Add your first symbol', emptyDescription: 'Search for an A share, ETF, or index above',
      sortByChange: 'By change',
      settingsTitle: 'Display settings', modeLabel: 'Menu bar mode', popoverModeTitle: 'Icon popover', popoverModeHint: 'Click the icon to view all',
      tickerPreview: 'Moutai 1420.00', tickerModeTitle: 'Quote rotation', tickerModeHint: 'Show quotes in the menu bar',
      refreshLabel: 'Quote refresh', refreshHint: 'Periodic snapshot recovery', rotateLabel: 'Rotation interval', rotateHint: 'Switch the menu bar symbol',
      autostartLabel: 'Launch at login', autostartHint: 'Stay quietly in the menu bar', languageLabel: 'Language', languageHint: 'Interface language',
      glassDensityLabel: 'Glass density', glassDensityHint: 'From clear to dense — how opaque the floating glass feels', glassDensityClear: 'Clear', glassDensityDense: 'Dense',
      resetAuthButton: 'Reset Longbridge authorization', permissionNote: 'OpenAPI quote permissions are separate from Longbridge App/Web permissions and depend on your account.',
      quitButton: 'Quit',
    },
    documentTitle: 'QuoteBar', searchPlaceholder: 'Search symbol or name', searchAria: 'Search A shares, ETFs, or indices',
    refreshAction: 'Refresh now', settingsAction: 'Settings', closeSettings: 'Close settings', connectButton: 'Connect Longbridge',
    connectingButton: 'Connecting…', authorizingButton: 'Waiting for browser authorization…', operationFailed: 'Operation failed',
    statusDisconnected: 'Not connected to Longbridge', statusConnecting: 'Connecting to Longbridge', statusAuthorizing: 'Waiting for browser authorization',
    liveReady: 'Live · Search ready', liveCatalog: 'Live · Loading symbol catalog', liveUpdated: 'Live · Updated',
    connectHint: 'A secure authorization page will open in your browser', authorizeHint: 'This window will resume after authorization',
    noSearchResults: 'No matching A shares, ETFs, or indices', addWatch: 'Add to watchlist', removeWatch: 'Remove from watchlist', refreshed: 'Quotes refreshed',
    sortByChangeAction: 'Sort by change %', editAction: 'Edit', doneAction: 'Done', dragHandle: 'Drag to reorder', toggleDetails: 'Click for details',
    detailOpen: 'Open', detailHigh: 'High', detailLow: 'Low', detailVolume: 'Volume', detailTurnover: 'Turnover',
    itemCount: (count) => `${count}`, seconds: (value) => `${value} sec`, languageName: 'English',
  },
};

let snapshot = null;
let searchResults = [];
let searchTimer = null;
let toastTimer = null;
// The one watchlist row with its detail area open (null = none). Kept
// outside renderWatchlist so a live push re-render does not collapse it.
let expandedSymbol = null;
// Edit mode (0.2.9): the header 编辑 button switches the list into a mode
// where rows show a drag handle and a delete button. Kept outside
// renderWatchlist like expandedSymbol so live pushes do not exit it.
let editMode = false;
// Symbol currently being dragged (null = no drag). While set, renderWatchlist
// skips rebuilding the list so the dragged element is not destroyed mid-drag.
let draggingSymbol = null;

// Market status line: phase comes from the backend (Rust market_status),
// the timestamp is formatted in China Standard Time.
const MARKET_STATUS = {
  zh: {
    trading: (time) => `交易中 · ${time} 收盘`,
    auction: (time) => `集合竞价 · ${time} 结束`,
    preOpen: (time) => `未开盘 · ${time} 集合竞价`,
    gap: (time) => `开盘前 · ${time} 开盘`,
    lunch: (time) => `午休中 · ${time} 开盘`,
    afterClose: (time) => `已收盘 · 下个交易日 ${time} 开盘`,
    weekend: (time) => `周末休市 · 下个交易日 ${time} 开盘`,
  },
  en: {
    trading: (time) => `Trading · closes ${time}`,
    auction: (time) => `Opening auction · ends ${time}`,
    preOpen: (time) => `Pre-open · auction ${time}`,
    gap: (time) => `Pre-open · opens ${time}`,
    lunch: (time) => `Lunch break · opens ${time}`,
    afterClose: (time) => `Closed · next session ${time}`,
    weekend: (time) => `Weekend · next session ${time}`,
  },
};

function renderMarketStatus() {
  const status = snapshot?.marketStatus;
  if (!status) { elements.marketStatusLine.textContent = ''; return; }
  const template = MARKET_STATUS[currentLanguage()][status.phase];
  if (!template) { elements.marketStatusLine.textContent = ''; return; }
  const time = formatMarketTime(status.phase === 'trading' || status.phase === 'auction' ? status.endsAt : status.nextOpen);
  elements.marketStatusLine.textContent = template(time);
}

function currentLanguage() {
  return snapshot?.settings?.language === 'en' ? 'en' : 'zh';
}

function t(key) {
  return I18N[currentLanguage()][key];
}

function applyLanguage() {
  const language = currentLanguage();
  const copy = I18N[language];
  document.documentElement.lang = language === 'en' ? 'en' : 'zh-CN';
  document.title = copy.documentTitle;
  Object.entries(copy.text).forEach(([id, value]) => {
    const element = $(`#${id}`);
    if (element) element.textContent = value;
  });
  elements.searchInput.placeholder = copy.searchPlaceholder;
  elements.searchInput.setAttribute('aria-label', copy.searchAria);
  [['#refreshButton', copy.refreshAction], ['#settingsButton', copy.settingsAction], ['#closeSettings', copy.closeSettings], ['#sortByChange', copy.sortByChangeAction]].forEach(([selector, label]) => {
    const button = $(selector);
    button.title = label;
    button.setAttribute('aria-label', label);
  });
  elements.autostartToggle.setAttribute('aria-label', copy.text.autostartLabel);
  elements.languageSelect.setAttribute('aria-label', copy.text.languageLabel);
  elements.glassDensitySlider.setAttribute('aria-label', copy.text.glassDensityLabel);
  [elements.refreshSelect, elements.rotateSelect].forEach((select) => {
    select.querySelectorAll('option').forEach((option) => { option.textContent = copy.seconds(option.value); });
  });
}

// Golden Gate glass density: 0 = clear, 100 = dense. Derives the fill
// alphas that styles.css reads as --glass-alpha* CSS variables.
// In dark mode the floating layers sit on a dark vibrancy backdrop, so they
// need more body than in light mode: at the same slider position a dark
// glass panel is more opaque, or bright desktop content bleeds through and
// kills the text contrast on search results and the settings sheet.
const darkModeQuery = window.matchMedia('(prefers-color-scheme: dark)');
function applyGlassDensity(value) {
  const density = Math.min(100, Math.max(0, Number(value) || 0));
  const root = document.documentElement.style;
  const ratio = density / 100;
  const dark = darkModeQuery.matches;
  root.setProperty('--glass-density', String(density));
  root.setProperty('--glass-alpha', (dark ? 0.3 + ratio * 0.45 : 0.12 + ratio * 0.5).toFixed(3));
  root.setProperty('--glass-alpha-strong', (dark ? 0.5 + ratio * 0.4 : 0.2 + ratio * 0.55).toFixed(3));
  root.setProperty('--glass-alpha-soft', (dark ? 0.14 + ratio * 0.32 : 0.06 + ratio * 0.3).toFixed(3));
  root.setProperty('--glass-alpha-toast', (dark ? 0.72 + ratio * 0.26 : 0.62 + ratio * 0.33).toFixed(3));
}
// Re-derive the alphas when the system switches between light and dark.
darkModeQuery.addEventListener('change', () => applyGlassDensity(elements.glassDensitySlider.value));

function escapeHtml(value) {
  return String(value ?? '').replace(/[&<>'"]/g, (character) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', "'": '&#39;', '"': '&quot;' })[character]);
}

function showToast(message) {
  clearTimeout(toastTimer);
  elements.toast.textContent = String(message || t('operationFailed'));
  elements.toast.hidden = false;
  toastTimer = setTimeout(() => { elements.toast.hidden = true; }, 3200);
}

function setBusy(button, busy, label = t('connectingButton')) {
  button.disabled = busy;
  const span = button.querySelector('span');
  if (span) span.textContent = busy ? label : t('connectButton');
}

function renderConnection() {
  const phase = snapshot?.status?.phase || 'disconnected';
  const connected = phase === 'connected';
  elements.connectCard.hidden = connected;
  elements.marketPanel.hidden = !connected;
  elements.toolbarSearch.hidden = !connected;
  elements.footerText.textContent = connected
    ? (snapshot.status.catalogReady ? t('liveReady') : t('liveCatalog'))
    : ({ connecting: t('statusConnecting'), authorizing: t('statusAuthorizing') })[phase] || t('statusDisconnected');
  elements.liveDot.className = `live-dot ${connected ? 'connected' : ['connecting', 'authorizing'].includes(phase) ? 'connecting' : ''}`;
  const waiting = ['connecting', 'authorizing'].includes(phase);
  setBusy(elements.connectButton, waiting, phase === 'authorizing' ? t('authorizingButton') : t('connectingButton'));
  elements.connectHint.textContent = phase === 'authorizing' ? t('authorizeHint') : t('connectHint');
}

function renderWatchlist() {
  // A live push re-render mid-drag would destroy the dragged element, so
  // the list is left untouched until the drag ends.
  if (draggingSymbol) return;
  const items = snapshot?.watchlist || [];
  const quotes = snapshot?.quotes || {};
  elements.watchCount.textContent = t('itemCount')(items.length);
  elements.emptyState.hidden = items.length > 0;
  elements.watchlist.innerHTML = items.map((item) => {
    const quote = quotes[item.symbol] || {};
    const changeTone = tone(quote.changePercent);
    // Details never open in edit mode: tapping a row there is for
    // dragging, not for expanding.
    const expanded = !editMode && expandedSymbol === item.symbol;
    const detail = `<div class="quote-detail" ${expanded ? '' : 'hidden'}>
      <span><i>${t('detailOpen')}</i><b>${formatPrice(quote.open, item.kind)}</b></span>
      <span><i>${t('detailHigh')}</i><b>${formatPrice(quote.high, item.kind)}</b></span>
      <span><i>${t('detailLow')}</i><b>${formatPrice(quote.low, item.kind)}</b></span>
      <span><i>${t('detailVolume')}</i><b>${formatVolume(quote.volume)}</b></span>
      <span><i>${t('detailTurnover')}</i><b>${formatMoney(quote.turnover)}</b></span>
    </div>`;
    const handle = editMode ? `<span class="drag-handle" tabindex="0" role="button" title="${t('dragHandle')}" aria-label="${t('dragHandle')}"><svg viewBox="0 0 24 24"><circle cx="9" cy="6" r="1.4"/><circle cx="15" cy="6" r="1.4"/><circle cx="9" cy="12" r="1.4"/><circle cx="15" cy="12" r="1.4"/><circle cx="9" cy="18" r="1.4"/><circle cx="15" cy="18" r="1.4"/></svg></span>` : '';
    const remove = editMode ? `<button class="remove-button" data-remove="${escapeHtml(item.symbol)}" title="${t('removeWatch')}" aria-label="${t('removeWatch')}"><svg viewBox="0 0 24 24"><path d="M5 12h14"/></svg></button>` : '';
    return `<article class="quote-row${expanded ? ' expanded' : ''}${editMode ? ' editing' : ''}" data-symbol="${escapeHtml(item.symbol)}" tabindex="0" role="button" aria-expanded="${expanded}" title="${editMode ? '' : t('toggleDetails')}">
      <div class="quote-main">
        ${handle}
        <div class="quote-name"><strong>${escapeHtml(item.name)}</strong><span>${escapeHtml(item.symbol)} <em class="kind-chip">${kindLabel(item.kind, currentLanguage())}</em></span></div>
        <div class="quote-price ${changeTone}"><strong>${formatPrice(quote.last, item.kind)}</strong><span>${formatPercent(quote.changePercent, currentLanguage())}</span></div>
        ${remove}
      </div>
      ${detail}
    </article>`;
  }).join('');
  const timestamps = Object.values(quotes).map((quote) => quote.timestamp).filter(Number.isFinite);
  if (timestamps.length) elements.footerText.textContent = `${t('liveUpdated')} ${formatTime(Math.max(...timestamps), currentLanguage())}`;
}

// Edit-mode header: the button reads 完成 while editing, and the sort
// control hides — sorting a list the user is dragging by hand makes no sense.
function renderEditButton() {
  elements.editButton.textContent = editMode ? t('doneAction') : t('editAction');
  elements.editButton.classList.toggle('active', editMode);
  elements.editButton.title = editMode ? t('doneAction') : t('editAction');
  elements.editButton.setAttribute('aria-label', editMode ? t('doneAction') : t('editAction'));
  elements.sortByChangeButton.hidden = editMode;
}

function renderSettings() {
  if (!snapshot) return;
  const settings = snapshot.settings;
  elements.refreshSelect.value = String(settings.refreshSeconds);
  elements.rotateSelect.value = String(settings.rotateSeconds);
  elements.autostartToggle.checked = Boolean(settings.openAtLogin);
  elements.languageSelect.value = settings.language || 'zh';
  elements.glassDensitySlider.value = String(settings.glassDensity ?? 50);
  applyGlassDensity(settings.glassDensity ?? 50);
  elements.modePicker.querySelectorAll('button').forEach((button) => button.classList.toggle('active', button.dataset.mode === settings.displayMode));
}

function render() {
  if (!snapshot) return;
  applyLanguage();
  renderEditButton();
  renderConnection();
  renderMarketStatus();
  renderWatchlist();
  renderSettings();
}

function renderSearchResults(message = '') {
  if (message) {
    elements.searchResults.innerHTML = `<div class="search-message">${escapeHtml(message)}</div>`;
  } else {
    elements.searchResults.innerHTML = searchResults.map((item, index) => `<div class="search-result">
      <div class="result-main"><strong>${escapeHtml(item.name)} <em class="result-kind">${kindLabel(item.kind, currentLanguage())}</em></strong><span>${escapeHtml(item.symbol)}</span></div>
      <button class="add-button" data-add-index="${index}" title="${t('addWatch')}"><svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg></button>
    </div>`).join('');
  }
  elements.searchResults.hidden = false;
}

async function connect() {
  setBusy(elements.connectButton, true);
  try {
    snapshot = await invoke('connect_longbridge');
    render();
  } catch (error) {
    showToast(error);
    snapshot = await invoke('get_state');
    render();
  } finally { setBusy(elements.connectButton, false); }
}

async function runSearch(query) {
  if (!query.trim()) { elements.searchResults.hidden = true; return; }
  elements.searchSpinner.hidden = false;
  try {
    searchResults = await invoke('search_securities', { query });
    renderSearchResults(searchResults.length ? '' : t('noSearchResults'));
  } catch (error) { renderSearchResults(error); }
  finally { elements.searchSpinner.hidden = true; }
}

function openSettings(open) {
  elements.settingsBackdrop.hidden = !open;
  elements.settingsSheet.classList.toggle('open', open);
  elements.settingsSheet.setAttribute('aria-hidden', String(!open));
}

async function updateSettings(patch) {
  try {
    snapshot = await invoke('update_settings', { patch });
    render();
  } catch (error) { showToast(error); }
}

elements.connectButton.addEventListener('click', connect);
$('#settingsButton').addEventListener('click', () => openSettings(true));
$('#closeSettings').addEventListener('click', () => openSettings(false));
elements.settingsBackdrop.addEventListener('click', () => openSettings(false));
$('#quitButton').addEventListener('click', () => invoke('quit_app'));
$('#refreshButton').addEventListener('click', async () => {
  try { snapshot = await invoke('refresh_quotes'); render(); showToast(t('refreshed')); }
  catch (error) { showToast(error); }
});

elements.searchInput.addEventListener('input', (event) => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(() => runSearch(event.target.value), 260);
});
elements.searchInput.addEventListener('keydown', (event) => { if (event.key === 'Escape') elements.searchResults.hidden = true; });
document.addEventListener('click', (event) => {
  if (!event.target.closest('.search-wrap')) elements.searchResults.hidden = true;
});

elements.searchResults.addEventListener('click', async (event) => {
  const button = event.target.closest('[data-add-index]');
  if (!button) return;
  const item = searchResults[Number(button.dataset.addIndex)];
  if (!item) return;
  button.disabled = true;
  try {
    snapshot = await invoke('add_watch_item', { item });
    elements.searchInput.value = '';
    elements.searchResults.hidden = true;
    render();
  } catch (error) { showToast(error); }
});

elements.watchlist.addEventListener('click', async (event) => {
  const removeButton = event.target.closest('[data-remove]');
  if (removeButton) {
    const symbol = removeButton.dataset.remove;
    try { snapshot = await invoke('remove_watch_item', { symbol }); if (expandedSymbol === symbol) expandedSymbol = null; render(); }
    catch (error) { showToast(error); }
    return;
  }
  // In edit mode a row tap is for dragging, never for expanding details.
  if (editMode) return;
  const row = event.target.closest('.quote-row');
  if (!row) return;
  const symbol = row.dataset.symbol;
  expandedSymbol = expandedSymbol === symbol ? null : symbol;
  renderWatchlist();
});

// Keyboard: Enter/Space on a focused row toggles its detail area.
// Buttons inside the row keep their own keyboard behaviour.
elements.watchlist.addEventListener('keydown', async (event) => {
  const handle = event.target.closest('.drag-handle');
  if (handle && (event.key === 'ArrowUp' || event.key === 'ArrowDown')) {
    // Keyboard reorder: the handle is focusable, so dragging is not
    // pointer-only. Focus returns to the moved row's handle afterwards.
    event.preventDefault();
    const row = handle.closest('.quote-row');
    const symbols = (snapshot?.watchlist || []).map((item) => item.symbol);
    const index = symbols.indexOf(row.dataset.symbol);
    const target = event.key === 'ArrowUp' ? index - 1 : index + 1;
    if (index < 0 || target < 0 || target >= symbols.length) return;
    [symbols[index], symbols[target]] = [symbols[target], symbols[index]];
    try {
      snapshot = await invoke('set_watchlist_order', { symbols });
      render();
      elements.watchlist.querySelector(`[data-symbol="${CSS.escape(row.dataset.symbol)}"] .drag-handle`)?.focus();
    } catch (error) { showToast(error); }
    return;
  }
  if (event.key !== 'Enter' && event.key !== ' ') return;
  const row = event.target.closest('.quote-row');
  if (!row || event.target.closest('button') || editMode) return;
  event.preventDefault();
  const symbol = row.dataset.symbol;
  expandedSymbol = expandedSymbol === symbol ? null : symbol;
  renderWatchlist();
});

elements.editButton.addEventListener('click', () => {
  editMode = !editMode;
  renderEditButton();
  renderWatchlist();
});

// Pointer-based drag reorder (edit mode only). HTML5 drag-and-drop does
// not reliably start a drag in the macOS WKWebView, so the drag is driven
// by pointer events instead: pointerdown on a row (handle or body, never
// the delete button) starts it, pointermove follows the pointer and marks
// the insertion point, pointerup commits, pointercancel aborts. The drop
// position is decided by which half of the hovered row the pointer is
// over; a line marks it.
let dragRow = null;
let dragStartY = 0;
let dragMoved = false;
let dragTarget = null;

function pointerDropTarget(clientY) {
  const rows = [...elements.watchlist.querySelectorAll('.quote-row')];
  let last = null;
  for (const row of rows) {
    if (row.dataset.symbol === draggingSymbol) continue;
    last = row;
    const rect = row.getBoundingClientRect();
    if (clientY < rect.top + rect.height / 2) return { symbol: row.dataset.symbol, before: true };
  }
  return last ? { symbol: last.dataset.symbol, before: false } : null;
}

function markDropTarget(target) {
  document.querySelectorAll('.quote-row.drop-before, .quote-row.drop-after')
    .forEach((row) => row.classList.remove('drop-before', 'drop-after'));
  if (!target) return;
  elements.watchlist.querySelector(`[data-symbol="${CSS.escape(target.symbol)}"]`)
    ?.classList.add(target.before ? 'drop-before' : 'drop-after');
}

function clearPointerDrag() {
  dragRow?.style.removeProperty('transform');
  dragRow = null;
  dragTarget = null;
  dragStartY = 0;
  dragMoved = false;
  draggingSymbol = null;
  document.querySelectorAll('.quote-row.drop-before, .quote-row.drop-after, .quote-row.dragging')
    .forEach((row) => row.classList.remove('drop-before', 'drop-after', 'dragging'));
}

async function commitPointerDrag(clientY) {
  const symbol = draggingSymbol;
  const target = pointerDropTarget(clientY);
  const symbols = (snapshot?.watchlist || []).map((item) => item.symbol);
  const from = symbols.indexOf(symbol);
  let next = null;
  if (from >= 0 && target) {
    next = [...symbols];
    next.splice(from, 1);
    let to = next.indexOf(target.symbol);
    if (!target.before) to += 1;
    next.splice(to, 0, symbol);
    if (next.join() === symbols.join()) next = null;
  }
  clearPointerDrag();
  if (!next) { renderWatchlist(); return; }
  try { snapshot = await invoke('set_watchlist_order', { symbols: next }); render(); }
  catch (error) { showToast(error); renderWatchlist(); }
}

elements.watchlist.addEventListener('pointerdown', (event) => {
  if (!editMode || event.button !== 0 || event.isPrimary === false) return;
  if (event.target.closest('[data-remove]')) return;
  const row = event.target.closest('.quote-row');
  if (!row) return;
  draggingSymbol = row.dataset.symbol;
  dragRow = row;
  dragStartY = event.clientY;
  dragMoved = false;
  dragTarget = null;
  row.classList.add('dragging');
  if (typeof row.setPointerCapture === 'function') {
    try { row.setPointerCapture(event.pointerId); } catch { /* older webview: moves still arrive while the pointer stays over the list */ }
  }
});

// Move/up/cancel listen on the window so the drag survives the pointer
// leaving the list; with pointer capture the events retarget to the row
// and still bubble here.
window.addEventListener('pointermove', (event) => {
  if (!draggingSymbol || !dragRow) return;
  const deltaY = event.clientY - dragStartY;
  if (deltaY !== 0) dragMoved = true;
  dragRow.style.transform = `translateY(${deltaY}px)`;
  dragTarget = pointerDropTarget(event.clientY);
  markDropTarget(dragTarget);
});

window.addEventListener('pointerup', async (event) => {
  if (!draggingSymbol) return;
  if (!dragMoved) { clearPointerDrag(); renderWatchlist(); return; }
  await commitPointerDrag(event.clientY);
});

window.addEventListener('pointercancel', () => {
  if (!draggingSymbol) return;
  clearPointerDrag();
  renderWatchlist();
});

// If the popover loses focus mid-drag (the window hides on blur), abort
// instead of leaving a half-dragged row behind.
window.addEventListener('blur', () => {
  if (!draggingSymbol) return;
  clearPointerDrag();
  renderWatchlist();
});

elements.sortByChangeButton.addEventListener('click', async () => {
  try { snapshot = await invoke('sort_watchlist_by_change'); render(); }
  catch (error) { showToast(error); }
});

elements.modePicker.addEventListener('click', (event) => {
  const button = event.target.closest('[data-mode]');
  if (button) updateSettings({ displayMode: button.dataset.mode });
});
elements.refreshSelect.addEventListener('change', () => updateSettings({ refreshSeconds: Number(elements.refreshSelect.value) }));
elements.rotateSelect.addEventListener('change', () => updateSettings({ rotateSeconds: Number(elements.rotateSelect.value) }));
elements.languageSelect.addEventListener('change', () => updateSettings({ language: elements.languageSelect.value }));
elements.glassDensitySlider.addEventListener('input', () => applyGlassDensity(elements.glassDensitySlider.value));
elements.glassDensitySlider.addEventListener('change', () => updateSettings({ glassDensity: Number(elements.glassDensitySlider.value) }));
elements.autostartToggle.addEventListener('change', async () => {
  try {
    if (elements.autostartToggle.checked) await enable(); else await disable();
    await updateSettings({ openAtLogin: elements.autostartToggle.checked });
  } catch (error) { elements.autostartToggle.checked = !elements.autostartToggle.checked; showToast(error); }
});
$('#resetAuthButton').addEventListener('click', async () => {
  try { snapshot = await invoke('reset_auth'); openSettings(false); render(); }
  catch (error) { showToast(error); }
});

async function initialize() {
  await listen('state-changed', ({ payload }) => { snapshot = payload; render(); });
  await listen('auth-started', ({ payload }) => {
    if (snapshot) snapshot.status = { ...snapshot.status, phase: 'authorizing', message: payload.message };
    render();
  });
  await listen('nonfatal-error', ({ payload }) => showToast(payload.message));

  try {
    snapshot = await invoke('get_state');
    const autostart = await isEnabled().catch(() => snapshot.settings.openAtLogin);
    if (autostart !== snapshot.settings.openAtLogin) await updateSettings({ openAtLogin: autostart });
    render();
  } catch (error) { showToast(error); }

  // The market phase can flip while the popover sits open (11:30 lunch,
  // 15:00 close). Re-read the snapshot once a minute — local only, no
  // extra network call — and update just the status line, so the watchlist
  // is not rebuilt under the user's cursor.
  const statusTimer = setInterval(async () => {
    if (!snapshot) return;
    try { snapshot = await invoke('get_state'); renderMarketStatus(); }
    catch { /* keep the last shown status; the next tick retries */ }
  }, 60000);
  // Lets `npm test` (Node) exit: in the real webview setInterval returns a
  // number and unref is a no-op there.
  statusTimer.unref?.();
}

initialize();
