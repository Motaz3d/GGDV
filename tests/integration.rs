use mizan::dict::{AccountRef, Directory};
use mizan::gold::{GgdV, GoldPrice};
use mizan::key::PixKey;
use mizan::money::Currency;
use mizan::qr;
use mizan::spi::{SettlementError, Spi};

#[test]
fn full_gold_transfer_flow() {
    // 1) الدليل: تسجيل مفتاح
    let mut dict = Directory::new();
    let key = PixKey::Phone("+966500000000".to_string());
    key.validate().unwrap();
    dict.register(key.clone(), AccountRef::new("BANK_A", "001", "12345")).unwrap();
    assert!(dict.resolve(&key).is_some());

    // 2) الأوراكل: سعر غرام الذهب (350.00 SAR للغرام)
    let price = GoldPrice::new(Currency::new("SAR"), 35_000, 1_700_000_000);

    // 3) قيمة ذهبية: 2 غرام
    let amount = GgdV::from_grams(2, price);
    assert_eq!(amount.to_money().minor_units, 70_000);

    // 4) التسوية
    let mut spi = Spi::new(Currency::new("SAR"));
    spi.fund("BANK_A", 100_000);
    spi.fund("BANK_B", 0);
    spi.settle("BANK_A", "BANK_B", &amount).unwrap();
    assert_eq!(spi.balance("BANK_A"), 30_000);
    assert_eq!(spi.balance("BANK_B"), 70_000);
}

#[test]
fn rejects_insufficient_funds() {
    let mut spi = Spi::new(Currency::new("SAR"));
    spi.fund("BANK_A", 10_000);
    spi.fund("BANK_B", 0);

    let price = GoldPrice::new(Currency::new("SAR"), 35_000, 0);
    let amount = GgdV::from_grams(1, price);

    assert_eq!(
        spi.settle("BANK_A", "BANK_B", &amount),
        Err(SettlementError::InsufficientFunds)
    );
}

#[test]
fn qr_payload_has_crc() {
    let payload = qr::build_payload(&[("00", "01"), ("58", "SA")]);
    assert!(payload.starts_with("000201"));
    // البنية: body + "6304" + CRC(4 خانات سداسية عشرية)
    let crc_tag = &payload[payload.len() - 8..payload.len() - 4];
    assert_eq!(crc_tag, "6304");
    let crc_part = &payload[payload.len() - 4..];
    assert_eq!(crc_part.len(), 4);
    assert!(crc_part.chars().all(|c| c.is_ascii_hexdigit()));
}
