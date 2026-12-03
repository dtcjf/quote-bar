export function formatPrice(value, kind = 'stock') {
  if (!Number.isFinite(value)) return '—';
  const digits = kind === 'etf' ? 3 : 2;
  return value.toLocaleString('zh-CN', { minimumFractionDigits: digits, maximumFractionDigits: digits });
}

export function formatPercent(value, language = 'zh') {
  if (!Number.isFinite(value)) return language === 'en' ? 'Waiting' : '等待行情';
  const sign = value > 0 ? '+' : '';
  return `${sign}${value.toFixed(2)}%`;
}

export function tone(value) {
  if (!Number.isFinite(value) || value === 0) return 'flat';
  return value > 0 ? 'up' : 'down';
}

export function kindLabel(kind, language = 'zh') {
  const labels = language === 'en'
    ? { stock: 'A Share', etf: 'ETF', index: 'Index' }
    : { stock: 'A股', etf: 'ETF', index: '指数' };
  return labels[kind] || kind;
}

export function formatTime(unixSeconds, language = 'zh') {
  if (!Number.isFinite(unixSeconds)) return language === 'en' ? 'No updates' : '尚无更新';
  return new Intl.DateTimeFormat(language === 'en' ? 'en-GB' : 'zh-CN', { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false }).format(new Date(unixSeconds * 1000));
}

export function formatVolume(value) {
  return formatLargeNumber(value, ['万股', '千万股', '亿股', '千亿股']);
}

// Turnover in yuan, same steps as volume but with money units — the user
// asked for 万 / 千万 / 亿 / 千亿 literally, so 千万 is kept as its own
// step instead of collapsing into 亿.
export function formatMoney(value) {
  return formatLargeNumber(value, ['万元', '千万元', '亿元', '千亿元']);
}

// Human-readable large numbers (0.2.9): everyday Chinese stock talk says
// "3.2亿" rather than "320,000,000". Below 10,000 keep the plain
// thousands-separated number; above that use 万 / 千万 / 亿 / 千亿 with
// at most 2 decimals and no trailing zeros (3.20亿 -> 3.2亿).
function formatLargeNumber(value, units) {
  if (!Number.isFinite(value)) return '—';
  const sign = value < 0 ? '-' : '';
  const abs = Math.abs(value);
  if (abs < 1e4) return `${sign}${Math.round(abs).toLocaleString('zh-CN')}`;
  const [divisor, unit] = abs < 1e7 ? [1e4, units[0]]
    : abs < 1e8 ? [1e7, units[1]]
    : abs < 1e11 ? [1e8, units[2]]
    : [1e11, units[3]];
  const scaled = (abs / divisor).toFixed(2).replace(/\.?0+$/, '');
  return `${sign}${scaled}${unit}`;
}

// Market session times are China Standard Time. Format them in
// Asia/Shanghai explicitly so the status line is right even if the Mac
// itself runs in another timezone.
export function formatMarketTime(unixSeconds) {
  if (!Number.isFinite(unixSeconds)) return '—';
  return new Intl.DateTimeFormat('zh-CN', { timeZone: 'Asia/Shanghai', hour: '2-digit', minute: '2-digit', hour12: false }).format(new Date(unixSeconds * 1000));
}
