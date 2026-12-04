//! Süzgeç değerlerinin metinden okunması: komut satırı ve web aynı kuralları
//! kullanır. Her hata `LogError::Invalid` olur; ileti kullanıcıya gösterilebilir
//! (yol ya da SQL içermez).

use moneywar_companies::EventKind;
use moneywar_society::Region;

use crate::LogError;

/// Metin süzgeçlerinin en uzun hali (bayt).
pub const MAX_TEXT: usize = 64;
/// Ay numarasının üst sınırı (oyunlar 500 ay; geniş tutuldu).
pub const MAX_MONTH: u32 = 100_000;

fn invalid(message: &str) -> LogError {
    LogError::Invalid(message.to_owned())
}

/// Uzunluğu sınırlı, boş olmayan metin.
pub fn text(value: &str, name: &str) -> Result<String, LogError> {
    let value = value.trim();
    if value.is_empty() || value.len() > MAX_TEXT {
        return Err(LogError::Invalid(format!(
            "{name}: 1–{MAX_TEXT} karakter olmalı"
        )));
    }
    Ok(value.to_owned())
}

/// Bölge: numara (0–6) ya da Türkçe adı (`Ege`, `Doğu Anadolu`).
pub fn region(value: &str) -> Result<i64, LogError> {
    let value = text(value, "bölge")?;
    if let Ok(number) = value.parse::<usize>() {
        return if number < Region::COUNT {
            i64::try_from(number).map_err(|_| LogError::Overflow)
        } else {
            Err(invalid("bölge numarası 0–6 olmalı"))
        };
    }
    let at = (Region::ALL.iter())
        .position(|r| r.name().to_lowercase() == value.to_lowercase())
        .ok_or_else(|| invalid("bilinmeyen bölge"))?;
    i64::try_from(at).map_err(|_| LogError::Overflow)
}

/// Bölgenin adı; numara geçersizse `None`.
pub fn region_name(index: i64) -> Option<&'static str> {
    (usize::try_from(index).ok())
        .and_then(|i| Region::ALL.get(i))
        .map(|r| r.name())
}

/// Bütün bölgelerin adları, numara sırasıyla.
pub fn region_names() -> Vec<&'static str> {
    Region::ALL.iter().map(|r| r.name()).collect()
}

/// Yapan: `firm`, `firm:F`, `F`, `independent`, `state`, `facility`.
pub fn actor(value: &str) -> Result<(String, Option<i64>), LogError> {
    let value = text(value, "yapan")?;
    let firm_id = |id: &str| {
        id.parse::<u32>()
            .map(i64::from)
            .map_err(|_| invalid("firma numarası sayı olmalı"))
    };
    if let Some(id) = value.strip_prefix("firm:") {
        return Ok(("firm".to_owned(), Some(firm_id(id)?)));
    }
    match value.as_str() {
        "firm" | "independent" | "state" | "facility" => Ok((value, None)),
        _ => firm_id(&value)
            .map(|id| ("firm".to_owned(), Some(id)))
            .map_err(|_| invalid("yapan: firm, firm:F, independent, state ya da facility")),
    }
}

/// Olay türü: bilinen adlardan biri (`facility.hire`, `trade.shipment`, …).
pub fn event_kind(value: &str) -> Result<String, LogError> {
    let value = text(value, "tür")?;
    (EventKind::ALL.iter())
        .find(|k| k.code() == value)
        .map(|k| k.code().to_owned())
        .ok_or_else(|| invalid("bilinmeyen olay türü"))
}

/// Ay: `0..=MAX_MONTH`.
pub fn month(value: &str) -> Result<u32, LogError> {
    match value.trim().parse::<u32>() {
        Ok(m) if m <= MAX_MONTH => Ok(m),
        _ => Err(LogError::Invalid(format!("ay 0–{MAX_MONTH} olmalı"))),
    }
}

/// Ay aralığı; iki uç da verilmezse `None`, biri verilirse öteki açık kalır.
pub fn month_range(from: Option<&str>, to: Option<&str>) -> Result<Option<(u32, u32)>, LogError> {
    if from.is_none() && to.is_none() {
        return Ok(None);
    }
    let from = from.map(month).transpose()?.unwrap_or(0);
    let to = to.map(month).transpose()?.unwrap_or(MAX_MONTH);
    if from > to {
        return Err(invalid("ay aralığında başlangıç sondan büyük"));
    }
    Ok(Some((from, to)))
}

/// `A..B` ya da tek ay (`A`).
pub fn month_span(value: &str) -> Result<(u32, u32), LogError> {
    let (from, to) = value.split_once("..").unwrap_or((value, value));
    month_range(Some(from), Some(to))?.ok_or_else(|| invalid("ay aralığı"))
}

/// Sınırlı sayı: boşsa `default`, `max`'tan büyükse hata.
pub fn bounded(value: Option<&str>, name: &str, default: u32, max: u32) -> Result<u32, LogError> {
    let Some(value) = value else {
        return Ok(default);
    };
    match value.trim().parse::<u32>() {
        Ok(n) if n <= max => Ok(n),
        _ => Err(LogError::Invalid(format!("{name}: 0–{max} olmalı"))),
    }
}

/// Oyun numarası (pozitif).
pub fn game(value: &str) -> Result<i64, LogError> {
    match value.trim().parse::<u32>() {
        Ok(n) if n > 0 => Ok(i64::from(n)),
        _ => Err(invalid("oyun numarası pozitif bir sayı olmalı")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_by_number_and_name() {
        assert_eq!(region("0").unwrap(), 0);
        assert_eq!(region("6").unwrap(), 6);
        assert!(region("7").is_err());
        assert!(region("-1").is_err());
        let name = region_name(3).unwrap();
        assert_eq!(region(name).unwrap(), 3);
        assert_eq!(region(&name.to_uppercase()).unwrap(), 3);
        assert!(region("Atlantis").is_err());
        assert!(region("").is_err());
        assert!(region(&"x".repeat(MAX_TEXT + 1)).is_err());
        assert_eq!(region_name(7), None);
        assert_eq!(region_name(-1), None);
        assert_eq!(region_names().len(), Region::COUNT);
    }

    #[test]
    fn actors() {
        assert_eq!(actor("firm:2").unwrap(), ("firm".to_owned(), Some(2)));
        assert_eq!(actor("3").unwrap(), ("firm".to_owned(), Some(3)));
        assert_eq!(actor("state").unwrap(), ("state".to_owned(), None));
        assert!(actor("firm:x").is_err());
        assert!(actor("firm:-1").is_err());
        assert!(actor("' OR 1=1 --").is_err());
    }

    #[test]
    fn kinds_months_and_bounds() {
        assert_eq!(event_kind("facility.hire").unwrap(), "facility.hire");
        assert!(event_kind("facility.hire'--").is_err());
        assert_eq!(month_range(None, None).unwrap(), None);
        assert_eq!(month_range(Some("5"), None).unwrap(), Some((5, MAX_MONTH)));
        assert!(month_range(Some("9"), Some("3")).is_err());
        assert!(month(&(MAX_MONTH + 1).to_string()).is_err());
        assert_eq!(month_span("3..9").unwrap(), (3, 9));
        assert_eq!(month_span("4").unwrap(), (4, 4));
        assert_eq!(bounded(None, "limit", 100, 500).unwrap(), 100);
        assert_eq!(bounded(Some("500"), "limit", 100, 500).unwrap(), 500);
        assert!(bounded(Some("501"), "limit", 100, 500).is_err());
        assert!(bounded(Some("-1"), "limit", 100, 500).is_err());
        assert!(game("0").is_err());
        assert!(game("1; DROP TABLE games").is_err());
        assert_eq!(game("12").unwrap(), 12);
    }
}
