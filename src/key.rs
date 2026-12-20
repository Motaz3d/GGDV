//! مفاتيح الدفع (PixKey) — المعرّفات البشرية التي تربط بحساب.

/// أنواع مفاتيح الدفع (مستوحاة من DICT في Pix).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PixKey {
    /// هاتف بصيغة E.164 (مثال: +966500000000).
    Phone(String),
    /// بريد إلكتروني.
    Email(String),
    /// رقم هوية/ضريبي.
    TaxId(String),
    /// مفتاح عشوائي (EVP).
    Random(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum KeyError {
    Invalid(String),
}

impl PixKey {
    /// تحقق بسيط من صحة المفتاح.
    pub fn validate(&self) -> Result<(), KeyError> {
        match self {
            PixKey::Phone(p) => {
                let ok = p.starts_with('+')
                    && p.len() >= 8
                    && p[1..].chars().all(|c| c.is_ascii_digit());
                if ok { Ok(()) } else { Err(KeyError::Invalid("phone".into())) }
            }
            PixKey::Email(e) => {
                let ok = e.contains('@') && e.len() >= 3;
                if ok { Ok(()) } else { Err(KeyError::Invalid("email".into())) }
            }
            PixKey::TaxId(t) => {
                let ok = !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
                if ok { Ok(()) } else { Err(KeyError::Invalid("tax id".into())) }
            }
            PixKey::Random(r) => {
                let ok = r.len() >= 8;
                if ok { Ok(()) } else { Err(KeyError::Invalid("random".into())) }
            }
        }
    }
}
