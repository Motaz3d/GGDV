//! **QR** — رمز الدفع (BR Code) بمعيار EMVCo: حقول TLV + CRC16.

/// يبني حقل TLV (وسم بطول 2، طول بطول 2، قيمة).
pub fn tlv(tag: &str, value: &str) -> String {
    format!("{}{:02}{}", tag, value.len(), value)
}

/// CRC16-CCITT (0xFFFF) بمعامل 0x1021.
pub fn crc16(data: &str) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for byte in data.bytes() {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// يبني حمولة QR كاملة (حقول TLV + CRC16 في النهاية).
pub fn build_payload(fields: &[(&str, &str)]) -> String {
    let mut body = String::new();
    for (tag, value) in fields {
        body.push_str(&tlv(tag, value));
    }
    let with_crc_tag = format!("{}6304", body);
    let crc = crc16(&with_crc_tag);
    format!("{}{:04X}", with_crc_tag, crc)
}
