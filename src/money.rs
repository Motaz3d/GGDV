//! العملات والأموال.

/// عملة ISO 4217 (مثل "SAR"، "AED"، "USD").
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Currency(pub String);

impl Currency {
    pub fn new(code: &str) -> Self {
        Currency(code.to_uppercase())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// مبلغ مالي بوحدات صغرى (مثلاً هللات/سنتات).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Money {
    pub currency: Currency,
    pub minor_units: i64,
}

impl Money {
    pub fn new(currency: Currency, minor_units: i64) -> Self {
        Money { currency, minor_units }
    }

    pub fn zero(currency: Currency) -> Self {
        Money { currency, minor_units: 0 }
    }
}
