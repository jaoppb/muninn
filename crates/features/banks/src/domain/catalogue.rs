//! The known banks, in the order they are made. A released key is never removed or renamed.

use super::known::{CardProduct, KnownBank};

const NUBANK: [CardProduct; 3] = [
    CardProduct::new("gold", "Gold"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("ultravioleta", "Ultravioleta"),
];

const ITAU: [CardProduct; 4] = [
    CardProduct::new("click", "Click"),
    CardProduct::new("uniclass", "Uniclass"),
    CardProduct::new("personnalite", "Personnalité"),
    CardProduct::new("the-one", "The One"),
];

const INTER: [CardProduct; 3] = [
    CardProduct::new("gold", "Gold"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("black", "Black"),
];

const BANCO_DO_BRASIL: [CardProduct; 3] = [
    CardProduct::new("gold", "Gold"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("infinite", "Infinite"),
];

const BRADESCO: [CardProduct; 4] = [
    CardProduct::new("neo", "Neo"),
    CardProduct::new("like", "Like"),
    CardProduct::new("signature", "Signature"),
    CardProduct::new("aeternum", "Aeternum"),
];

const SANTANDER: [CardProduct; 4] = [
    CardProduct::new("sx", "SX"),
    CardProduct::new("elite", "Elite"),
    CardProduct::new("unique", "Unique"),
    CardProduct::new("unlimited", "Unlimited"),
];

const C6_BANK: [CardProduct; 3] = [
    CardProduct::new("standard", "Standard"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("carbon", "Carbon"),
];

const XP_INVESTMENTS: [CardProduct; 1] = [CardProduct::new("infinite", "Infinite")];

pub(super) const CATALOGUE: [KnownBank; 20] = [
    KnownBank::new("nubank", "Nubank")
        .drawn("brand-nubank")
        .issuing(&NUBANK),
    KnownBank::new("itau", "Itaú")
        .drawn("brand-itau")
        .issuing(&ITAU),
    KnownBank::new("inter", "Inter")
        .drawn("brand-inter")
        .issuing(&INTER),
    KnownBank::new("banco-do-brasil", "Banco do Brasil")
        .drawn("brand-banco-do-brasil")
        .issuing(&BANCO_DO_BRASIL),
    KnownBank::new("bradesco", "Bradesco")
        .drawn("brand-bradesco")
        .issuing(&BRADESCO),
    KnownBank::new("caixa", "Caixa").issuing(&INTER),
    KnownBank::new("santander", "Santander").issuing(&SANTANDER),
    KnownBank::new("c6", "C6 Bank").issuing(&C6_BANK),
    KnownBank::new("btg-pactual", "BTG Pactual").issuing(&INTER),
    KnownBank::new("xp", "XP").issuing(&XP_INVESTMENTS),
    KnownBank::new("mercado-pago", "Mercado Pago"),
    KnownBank::new("picpay", "PicPay"),
    KnownBank::new("neon", "Neon"),
    KnownBank::new("sicoob", "Sicoob"),
    KnownBank::new("sicredi", "Sicredi"),
    KnownBank::new("banrisul", "Banrisul"),
    KnownBank::new("safra", "Safra"),
    KnownBank::new("pagbank", "PagBank"),
    KnownBank::new("banco-pan", "Banco Pan"),
    KnownBank::new("wise", "Wise"),
];
