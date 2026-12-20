//! **SPI** — نظام الدفع الفوري: تسوية فورية بين البنوك في أموال البنك المركزي.

use std::collections::HashMap;

use crate::gold::GgdV;
use crate::money::{Currency, Money};

#[derive(Debug, PartialEq, Eq)]
pub enum SettlementError {
    UnknownBank(String),
    InsufficientFunds,
    NonPositiveAmount,
    CurrencyMismatch,
}

/// محرّك التسوية: يحفظ أرصدة التسوية للبنوك ويسوّي التحويلات فورًا وذرّيًا.
pub struct Spi {
    /// رصيد التسوية لكل بنك بالوحدات الصغرى (بعملة التسوية).
    balances: HashMap<String, i64>,
    /// عملة التسوية.
    currency: Currency,
}

impl Spi {
    pub fn new(currency: Currency) -> Self {
        Spi { balances: HashMap::new(), currency }
    }

    /// تمويل حساب تسوية بنك.
    pub fn fund(&mut self, bank: &str, amount_minor: i64) {
        *self.balances.entry(bank.to_string()).or_insert(0) += amount_minor;
    }

    pub fn balance(&self, bank: &str) -> i64 {
        *self.balances.get(bank).unwrap_or(&0)
    }

    /// تسوية تحويل بالقيمة الذهبية المُجمَّدة (GGDv).
    pub fn settle(&mut self, from: &str, to: &str, amount: &GgdV) -> Result<Money, SettlementError> {
        let money = amount.to_money();
        if money.currency != self.currency {
            return Err(SettlementError::CurrencyMismatch);
        }
        self.settle_money(from, to, &money)?;
        Ok(money)
    }

    /// تسوية تحويل بعملة التسوية.
    pub fn settle_money(&mut self, from: &str, to: &str, money: &Money) -> Result<(), SettlementError> {
        if money.currency != self.currency {
            return Err(SettlementError::CurrencyMismatch);
        }
        if money.minor_units <= 0 {
            return Err(SettlementError::NonPositiveAmount);
        }
        if !self.balances.contains_key(from) {
            return Err(SettlementError::UnknownBank(from.to_string()));
        }
        if !self.balances.contains_key(to) {
            return Err(SettlementError::UnknownBank(to.to_string()));
        }
        let from_balance = *self.balances.get(from).unwrap();
        if from_balance < money.minor_units {
            return Err(SettlementError::InsufficientFunds);
        }
        *self.balances.get_mut(from).unwrap() -= money.minor_units;
        *self.balances.get_mut(to).unwrap() += money.minor_units;
        Ok(())
    }
}
