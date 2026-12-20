//! # ميزان (Mizan) — نواة نظام دفع فوري عربي مفتوح المصدر
//!
//! مستوحى من معمارية Pix البرازيلي، ويضيف وحدة قيمة ذهبية **GGDv**
//! (قيمة غرام ذهب عند توقيت محدد).
//!
//! ## الطبقات
//! - [`spi`]: محرّك التسوية الفوري (SPI).
//! - [`dict`]: دليل المعرّفات (DICT).
//! - [`qr`]: رمز الدفع (BR Code) بمعيار EMVCo.
//! - [`gold`]: وحدة القيمة الذهبية GGDv.
//! - [`key`]: مفاتيح الدفع.
//! - [`money`]: العملات والأموال.
//!
//! ## مثال
//! ```
//! use mizan::{Currency, GoldPrice, GgdV};
//!
//! let price = GoldPrice::new(Currency::new("SAR"), 35000, 1_700_000_000);
//! let amount = GgdV::from_grams(2, price);
//! assert_eq!(amount.to_money().minor_units, 70_000);
//! ```

pub mod money;
pub mod gold;
pub mod key;
pub mod dict;
pub mod spi;
pub mod qr;

pub use money::{Currency, Money};
pub use gold::{GgdV, GoldPrice};
pub use key::PixKey;
pub use dict::{AccountRef, Directory};
pub use spi::Spi;
