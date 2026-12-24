//! The known banks, in the order they are made. A released key is never removed or renamed.

use super::known::{CardProduct, KnownBank};

const NUBANK: [CardProduct; 4] = [
    CardProduct::new("gold", "Gold"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("ultravioleta", "Ultravioleta"),
    CardProduct::new("croma", "Croma"),
];

const ITAU: [CardProduct; 4] = [
    CardProduct::new("click", "Click"),
    CardProduct::new("uniclass", "Uniclass"),
    CardProduct::new("personnalite", "Personnalité"),
    CardProduct::new("the-one", "The One"),
];

const INTER: [CardProduct; 5] = [
    CardProduct::new("gold", "Gold"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("black", "Black"),
    CardProduct::new("prime", "Prime"),
    CardProduct::new("win", "Win"),
];

/// Also what BTG Pactual issues.
const CAIXA: [CardProduct; 3] = [
    CardProduct::new("gold", "Gold"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("black", "Black"),
];

const BANCO_DO_BRASIL: [CardProduct; 3] = [
    CardProduct::new("gold", "Gold"),
    CardProduct::new("platinum", "Platinum"),
    CardProduct::new("infinite", "Infinite"),
];

const BRADESCO: [CardProduct; 6] = [
    CardProduct::new("neo", "Neo"),
    CardProduct::new("like", "Like"),
    CardProduct::new("signature", "Signature"),
    CardProduct::new("aeternum", "Aeternum"),
    CardProduct::new("prime", "Prime"),
    CardProduct::new("black", "Black"),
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
    KnownBank::new("caixa", "Caixa")
        .drawn("brand-caixa")
        .issuing(&CAIXA),
    KnownBank::new("santander", "Santander")
        .drawn("brand-santander")
        .issuing(&SANTANDER),
    KnownBank::new("c6", "C6 Bank")
        .drawn("brand-c6")
        .issuing(&C6_BANK),
    KnownBank::new("btg-pactual", "BTG Pactual")
        .drawn("brand-btg-pactual")
        .issuing(&CAIXA),
    KnownBank::new("xp", "XP")
        .drawn("brand-xp")
        .issuing(&XP_INVESTMENTS),
    KnownBank::new("mercado-pago", "Mercado Pago").drawn("brand-mercado-pago"),
    KnownBank::new("picpay", "PicPay").drawn("brand-picpay"),
    KnownBank::new("neon", "Neon").drawn("brand-neon"),
    KnownBank::new("sicoob", "Sicoob").drawn("brand-sicoob"),
    KnownBank::new("sicredi", "Sicredi").drawn("brand-sicredi"),
    KnownBank::new("banrisul", "Banrisul").drawn("brand-banrisul"),
    KnownBank::new("safra", "Safra").drawn("brand-safra"),
    KnownBank::new("pagbank", "PagBank").drawn("brand-pagbank"),
    KnownBank::new("banco-pan", "Banco Pan").drawn("brand-banco-pan"),
    KnownBank::new("wise", "Wise").drawn("brand-wise"),
];
