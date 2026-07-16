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
