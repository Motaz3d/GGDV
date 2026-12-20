//! وحدة القيمة الذهبية **GGDv** — قيمة غرام ذهب عند توقيت محدد.
//!
//! الفكرة: كل مبلغ يُقوَّم بعدد من غرامات الذهب، ويُقفل سعره عند لحظة
//! الإنشاء (من الأوراكل الموحّد)، فلا يتغير بعد ذلك.

use crate::money::{Currency, Money};

/// سعر غرام الذهب بعملة معيّنة عند لحظة محددة (من الأوراكل الموحّد).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoldPrice {
    /// عملة التسعير.
    pub currency: Currency,
    /// سعر الغرام الواحد بالوحدات الصغرى للعملة.
    pub price_per_gram_minor: i64,
    /// الطابع الزمني (ثواني يونكس، UTC).
    pub timestamp: i64,
}

impl GoldPrice {
    pub fn new(currency: Currency, price_per_gram_minor: i64, timestamp: i64) -> Self {
        GoldPrice { currency, price_per_gram_minor, timestamp }
    }
}

/// **GGDv** — قيمة غرام ذهب عند توقيت محدد.
///
/// تحمل القيمة السعر المُجمَّد والطابع الزمني، فلا يتغير المبلغ بعد التثبيت.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GgdV {
    /// كمية الذهب بالميكروغرام (1 غرام = 1_000_000).
    pub grams_micro: i64,
    /// السعر المُجمَّد لحظة الإنشاء.
    pub price: GoldPrice,
}

impl GgdV {
    /// ينشئ قيمة من عدد صحيح من الغرامات.
    pub fn from_grams(grams: i64, price: GoldPrice) -> Self {
        GgdV { grams_micro: grams.saturating_mul(1_000_000), price }
    }

    /// ينشئ قيمة من الميكروغرام.
    pub fn from_micro(grams_micro: i64, price: GoldPrice) -> Self {
        GgdV { grams_micro, price }
    }

    /// القيمة بالعملة عند السعر المُجمَّد.
    pub fn to_money(&self) -> Money {
        let minor = (self.grams_micro as i128 * self.price.price_per_gram_minor as i128 / 1_000_000) as i64;
        Money::new(self.price.currency.clone(), minor)
    }
}
