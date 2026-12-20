use mizan::{AccountRef, Currency, Directory, GgdV, GoldPrice, PixKey, Spi};

fn main() {
    // 1) الأوراكل: سعر غرام الذهب (350.00 SAR للغرام)
    let price = GoldPrice::new(Currency::new("SAR"), 35_000, 1_700_000_000);

    // 2) القيمة الذهبية: 2 غرام
    let amount = GgdV::from_grams(2, price);
    println!("2 GGDv = {} هللة", amount.to_money().minor_units);

    // 3) الدليل: تسجيل مفتاح
    let mut dict = Directory::new();
    let key = PixKey::Phone("+966500000000".to_string());
    dict.register(key.clone(), AccountRef::new("BANK_B", "001", "12345")).unwrap();
    println!("المفتاح مسجّل: {:?}", dict.resolve(&key));

    // 4) التسوية
    let mut spi = Spi::new(Currency::new("SAR"));
    spi.fund("BANK_A", 100_000);
    spi.fund("BANK_B", 0);
    let settled = spi.settle("BANK_A", "BANK_B", &amount).unwrap();
    println!("تمت التسوية بمبلغ {} هللة", settled.minor_units);
    println!("رصيد BANK_A = {}", spi.balance("BANK_A"));
    println!("رصيد BANK_B = {}", spi.balance("BANK_B"));
}
