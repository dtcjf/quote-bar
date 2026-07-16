use longbridge::{Decimal, quote::{PushQuote, SecurityBoard, SecurityQuote}};

use crate::models::{CatalogEntry, QuoteData};

fn normalize(value: &str) -> String {
    value.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_uppercase).collect()
}

fn score(item: &CatalogEntry, query: &str) -> Option<u8> {
    let needle = normalize(query);
    let symbol = normalize(&item.symbol);
    let ticker = symbol.split('.').next().unwrap_or(&symbol);
    let names = [&item.name_cn, &item.name_hk, &item.name_en].map(|name| normalize(name));
    if needle.is_empty() { return None; }
    if symbol == needle || ticker == needle { return Some(0); }
    if ticker.starts_with(&needle) { return Some(1); }
    if names.iter().any(|name| name == &needle) { return Some(2); }
    if names.iter().any(|name| name.starts_with(&needle)) { return Some(3); }
    if ticker.contains(&needle) { return Some(4); }
    names.iter().any(|name| name.contains(&needle)).then_some(5)
}

pub fn rank_catalog(catalog: &[CatalogEntry], query: &str, limit: usize) -> Vec<CatalogEntry> {
    let mut matches: Vec<_> = catalog
        .iter()
        .filter_map(|item| score(item, query).map(|rank| (rank, item.clone())))
        .collect();
    matches.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.symbol.cmp(&b.1.symbol)));
    matches.into_iter().take(limit).map(|(_, item)| item).collect()
}

fn looks_like_etf(symbol: &str, name: &str) -> bool {
    let ticker = symbol.split('.').next().unwrap_or_default();
    let name = normalize(name);
    name.contains("ETF")
        || name.contains("交易型开放式")
        || (symbol.ends_with(".SZ") && ticker.starts_with("159"))
        || (symbol.ends_with(".SH")
            && ["51", "52", "56", "58", "59"].iter().any(|prefix| ticker.starts_with(prefix)))
}

fn looks_like_equity(symbol: &str) -> bool {
    let ticker = symbol.split('.').next().unwrap_or_default();
    if symbol.ends_with(".SH") {
        ["600", "601", "603", "605", "688", "689"].iter().any(|prefix| ticker.starts_with(prefix))
    } else if symbol.ends_with(".SZ") {
        ["000", "001", "002", "003", "300", "301"].iter().any(|prefix| ticker.starts_with(prefix))
    } else {
        false
    }
}

pub fn classify(symbol: &str, name: &str, board: Option<SecurityBoard>) -> Option<&'static str> {
    if symbol.len() != 9 || (!symbol.ends_with(".SH") && !symbol.ends_with(".SZ")) {
        return None;
    }
    if board == Some(SecurityBoard::CNIX) { return Some("index"); }
    if looks_like_etf(symbol, name) { return Some("etf"); }
    let equity_board = matches!(board,
        None
        | Some(SecurityBoard::SHMainConnect)
        | Some(SecurityBoard::SHMainNonConnect)
        | Some(SecurityBoard::SHSTAR)
        | Some(SecurityBoard::SZMainConnect)
        | Some(SecurityBoard::SZMainNonConnect)
        | Some(SecurityBoard::SZGEMConnect)
        | Some(SecurityBoard::SZGEMNonConnect)
    );
    (equity_board && looks_like_equity(symbol)).then_some("stock")
}

fn decimal(value: Decimal) -> Option<f64> {
    value.to_string().parse::<f64>().ok()
}

fn calculate_change(quote: &mut QuoteData) {
    if let (Some(last), Some(previous)) = (quote.last, quote.prev_close) {
        quote.change = Some(last - previous);
        quote.change_percent = (previous != 0.0).then_some((last - previous) / previous * 100.0);
    }
}

pub fn from_snapshot(value: SecurityQuote) -> QuoteData {
    let mut quote = QuoteData {
        symbol: value.symbol,
        last: decimal(value.last_done),
        prev_close: decimal(value.prev_close),
        open: decimal(value.open),
        high: decimal(value.high),
        low: decimal(value.low),
        volume: Some(value.volume),
        turnover: decimal(value.turnover),
        timestamp: Some(value.timestamp.unix_timestamp()),
        ..Default::default()
    };
    calculate_change(&mut quote);
    quote
}

pub fn merge_push(mut previous: QuoteData, symbol: String, value: PushQuote) -> QuoteData {
    previous.symbol = symbol;
    if value.last_done != Decimal::ZERO { previous.last = decimal(value.last_done); }
    if value.open != Decimal::ZERO { previous.open = decimal(value.open); }
    if value.high != Decimal::ZERO { previous.high = decimal(value.high); }
    if value.low != Decimal::ZERO { previous.low = decimal(value.low); }
    if value.volume != 0 { previous.volume = Some(value.volume); }
    if value.turnover != Decimal::ZERO { previous.turnover = decimal(value.turnover); }
    if value.timestamp.unix_timestamp() > 0 { previous.timestamp = Some(value.timestamp.unix_timestamp()); }
    calculate_change(&mut previous);
    previous
}

pub fn format_tray(name: &str, kind: &str, quote: Option<&QuoteData>) -> String {
    let short_name: String = name.chars().take(6).collect();
    let Some(quote) = quote else { return format!("{short_name} --"); };
    let Some(last) = quote.last else { return format!("{short_name} --"); };
    let price = if kind == "etf" { format!("{last:.3}") } else { format!("{last:.2}") };
    match quote.change_percent {
        Some(percent) if percent > 0.0 => format!("{short_name} {price} ▲+{percent:.2}%"),
        Some(percent) if percent < 0.0 => format!("{short_name} {price} ▼{percent:.2}%"),
        Some(percent) => format!("{short_name} {price} •{percent:.2}%"),
        None => format!("{short_name} {price}"),
    }
}

pub fn is_valid_cn_symbol(symbol: &str) -> bool {
    symbol.len() == 9
        && symbol.as_bytes()[..6].iter().all(u8::is_ascii_digit)
        && (symbol.ends_with(".SH") || symbol.ends_with(".SZ"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(symbol: &str, name: &str) -> CatalogEntry {
        CatalogEntry { symbol: symbol.into(), name_cn: name.into(), name_hk: String::new(), name_en: String::new() }
    }

    #[test]
    fn exact_symbol_ranks_before_name_match() {
        let catalog = vec![item("510300.SH", "沪深300ETF"), item("600519.SH", "贵州茅台")];
        let result = rank_catalog(&catalog, "510300", 10);
        assert_eq!(result[0].symbol, "510300.SH");
    }

    #[test]
    fn classifies_required_instruments() {
        assert_eq!(classify("000300.SH", "沪深300", Some(SecurityBoard::CNIX)), Some("index"));
        assert_eq!(classify("510300.SH", "沪深300ETF", None), Some("etf"));
        assert_eq!(classify("600519.SH", "贵州茅台", Some(SecurityBoard::SHMainConnect)), Some("stock"));
        assert_eq!(classify("200002.SZ", "万科B", None), None);
    }

    #[test]
    fn formats_rotating_menu_title() {
        let quote = QuoteData { last: Some(12.34), change_percent: Some(1.25), ..Default::default() };
        assert_eq!(format_tray("测试股份", "stock", Some(&quote)), "测试股份 12.34 ▲+1.25%");
    }
}
