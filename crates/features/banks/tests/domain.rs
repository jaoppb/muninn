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
    ("Nubank", &["Gold", "Platinum", "Ultravioleta", "Croma"]),
    (
        "Itaú",
        &["Click", "Uniclass", "Personnalité", "The One", "Platinum"],
    ),
    ("Inter", &["Gold", "Platinum", "Black", "Prime", "Win"]),
    (
        "Banco do Brasil",
        &["Gold", "Platinum", "Infinite", "Altus"],
    ),
    (
        "Bradesco",
        &["Neo", "Like", "Signature", "Aeternum", "Prime", "Black"],
    ),
    (
        "C6 Bank",
        &["Standard", "Platinum", "Carbon", "Black", "Graphene"],
    ),
    ("Santander", &["SX", "Elite", "Unique", "Unlimited", "Free"]),
    ("Caixa", &["Gold", "Platinum", "Black", "Infinite", "Ícone"]),
    ("BTG Pactual", &["Gold", "Platinum", "Black", "Ultrablue"]),
    ("XP", &["Infinite", "Legacy", "One"]),
    ("Wise", &[]),
];

/// The newest keys of each bank that got some, in the order they are offered.
const ADDED_KEYS: [(&str, &[&str]); 7] = [
    ("itau", &["the-one", "platinum"]),
    ("c6", &["black", "graphene"]),
    ("santander", &["unlimited", "free"]),
    ("xp", &["legacy", "one"]),
    ("btg-pactual", &["black", "ultrablue"]),
    ("caixa", &["infinite", "icone"]),
    ("banco-do-brasil", &["infinite", "altus"]),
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
fn every_known_bank_has_the_brand_icon_of_its_key() {
    for known in KnownBank::all() {
        let expected = format!("brand-{}", known.key());
        assert_eq!(
            known.icon().map(Icon::key),
            Some(expected.as_str()),
            "{}",
            known.name()
        );
    }
}

#[test]
fn each_known_bank_offers_its_closed_list_of_card_products() {
    for (bank, offered) in OFFERED {
        assert_eq!(products(bank), offered, "{bank}");
    }
}

/// A product key is stored on cards for good, so it is spelled out here.
#[test]
fn a_card_product_keeps_its_key() {
    for (bank, keys) in ADDED_KEYS {
        let known = KnownBank::find(bank).unwrap();
        let offered: Vec<_> = known.products().iter().map(CardProduct::key).collect();
        assert!(offered.ends_with(keys), "{bank}: {offered:?}");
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
