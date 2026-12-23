//! The rules of a bank and the catalogue of the known ones.

use muninn_banks::domain::{
    Bank, BankDetails, BankError, BankEvent, BankId, BankLabel, BankName, BankState, CardProduct,
    Institution, KnownBank,
};
use muninn_core::Uuid;
use muninn_core::event_store::Aggregate as _;
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;

const NAMES: [&str; 20] = [
    "Nubank",
    "Itaú",
    "Inter",
    "Banco do Brasil",
    "Bradesco",
    "Caixa",
    "Santander",
    "C6 Bank",
    "BTG Pactual",
    "XP",
    "Mercado Pago",
    "PicPay",
    "Neon",
    "Sicoob",
    "Sicredi",
    "Banrisul",
    "Safra",
    "PagBank",
    "Banco Pan",
    "Wise",
];

fn products(name: &str) -> Vec<&'static str> {
    let found = KnownBank::all().iter().find(|known| known.name() == name);
    found.map_or_else(Vec::new, |known| {
        known.products().iter().map(CardProduct::name).collect()
    })
}

/// What each known bank offers; the others offer nothing.
const OFFERED: [(&str, &[&str]); 11] = [
    ("Nubank", &["Gold", "Platinum", "Ultravioleta"]),
    ("Itaú", &["Click", "Uniclass", "Personnalité", "The One"]),
    ("Inter", &["Gold", "Platinum", "Black"]),
    ("Banco do Brasil", &["Gold", "Platinum", "Infinite"]),
    ("Bradesco", &["Neo", "Like", "Signature", "Aeternum"]),
    ("C6 Bank", &["Standard", "Platinum", "Carbon"]),
    ("Santander", &["SX", "Elite", "Unique", "Unlimited"]),
    ("Caixa", &["Gold", "Platinum", "Black"]),
    ("BTG Pactual", &["Gold", "Platinum", "Black"]),
    ("XP", &["Infinite"]),
    ("Wise", &[]),
];

#[test]
fn the_catalogue_holds_the_twenty_known_banks_with_unique_keys() {
    let names: Vec<_> = KnownBank::all().iter().map(KnownBank::name).collect();
    assert_eq!(names, NAMES);
    let mut keys: Vec<_> = KnownBank::all().iter().map(KnownBank::key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 20);
}

#[test]
fn only_the_five_banks_with_a_logo_have_an_icon() {
    let drawn: Vec<_> = KnownBank::all()
        .iter()
        .filter_map(|known| known.icon().map(Icon::key))
        .collect();
    let expected = [
        "brand-nubank",
        "brand-itau",
        "brand-inter",
        "brand-banco-do-brasil",
        "brand-bradesco",
    ];
    assert_eq!(drawn, expected);
}

#[test]
fn each_known_bank_offers_its_closed_list_of_card_products() {
    for (bank, offered) in OFFERED {
        assert_eq!(products(bank), offered, "{bank}");
    }
}

#[test]
fn a_seeded_id_depends_on_the_person_and_the_known_bank_only() {
    let ana = UserId::from(Uuid::from_u128(1));
    let bea = UserId::from(Uuid::from_u128(2));
    let [nubank, itau, ..] = KnownBank::all() else {
        panic!("two banks");
    };
    assert_eq!(nubank.seeded_id(ana), nubank.seeded_id(ana));
    assert_ne!(nubank.seeded_id(ana), nubank.seeded_id(bea));
    assert_ne!(nubank.seeded_id(ana), itau.seeded_id(ana));
}

/// The ids of seeded banks are stored for good, so the derivation never changes.
#[test]
fn the_derivation_of_a_seeded_id_is_frozen() {
    let owner = UserId::from(Uuid::from_u128(1));
    let seeded: BankId = KnownBank::find("nubank").unwrap().seeded_id(owner);
    assert_eq!(seeded.to_string(), "cfd7090e-1c62-53fe-b087-89f01f103017");
}

/// The ids of adopted banks are stored for good, so the derivation never changes.
#[test]
fn the_derivation_of_an_adopted_id_is_frozen() {
    let owner = UserId::from(Uuid::from_u128(1));
    let typed = Institution::parse(" Cooperativa  AZUL ").unwrap();
    assert_eq!(
        typed.derived_id(owner).to_string(),
        "17e2f9ce-07be-5c8b-b5de-bb8a818a63bf"
    );
}

#[test]
fn a_name_is_tidied_and_has_1_to_50_characters() {
    assert_eq!(BankName::parse("  Banco   X ").unwrap().as_str(), "Banco X");
    assert!(BankName::parse("   ").is_err());
    assert!(BankName::parse(&"x".repeat(51)).is_err());
    assert!(BankName::parse("a\u{7}b").is_err());
    let same = BankName::parse("ITAÚ").unwrap().key();
    assert_eq!(same, BankName::parse("itau").unwrap().key());
}

#[test]
fn an_archived_bank_is_archived_once_and_comes_back() {
    let name = BankName::parse("Banco X").unwrap();
    let bank = Bank::new(BankDetails::new(BankLabel::new(name, None), None));
    let archived = bank.clone().after(&BankEvent::Archived).unwrap();
    assert_eq!(archived.state(), BankState::Archived);
    assert_eq!(archived.state().archive(), Err(BankError::AlreadyArchived));
    assert_eq!(bank.state().unarchive(), Err(BankError::NotArchived));
}

#[test]
fn a_history_starts_with_the_creation() {
    let renamed = BankEvent::Renamed(BankName::parse("x").unwrap());
    assert_eq!(Bank::fold([&renamed]), Err(BankError::Uncreated));
}
