//! The institution a bank account was typed at before accounts picked a bank, read as a bank.

use muninn_core::Uuid;
use muninn_core::ids::UserId;

use super::{BankId, BankName, InvalidName, KnownBank};

/// What the known banks were also typed as, folded, with the key of each (the brand aliases
/// that openings of version 1 answered to).
const ALIASES: [(&str, &str); 7] = [
    ("banco bradesco", "bradesco"),
    ("banco inter", "inter"),
    ("banco itau", "itau"),
    ("itau unibanco", "itau"),
    ("bb", "banco-do-brasil"),
    ("nu", "nubank"),
    ("nu bank", "nubank"),
];

fn answering_to(name: &BankName) -> Option<&'static KnownBank> {
    let asked = name.key();
    let alias = ALIASES.iter().find(|(alias, _)| *alias == asked.as_str());
    if let Some((_, key)) = alias {
        return KnownBank::find(key);
    }
    let same =
        |known: &&KnownBank| BankName::parse(known.name()).is_ok_and(|title| title.key() == asked);
    KnownBank::all().iter().find(same)
}

/// A typed institution: the name its bank has and the known bank it stands for.
#[derive(Debug, Clone)]
pub struct Institution {
    name: BankName,
    known: Option<&'static KnownBank>,
}

impl Institution {
    /// Reads `raw`, cut to the length of a bank name.
    ///
    /// # Errors
    ///
    /// When it is empty or holds a control character.
    pub fn parse(raw: &str) -> Result<Self, InvalidName> {
        let name = BankName::truncated(raw)?;
        let known = answering_to(&name);
        Ok(Self { name, known })
    }

    /// The name of its bank.
    #[must_use]
    pub const fn name(&self) -> &BankName {
        &self.name
    }

    /// The bank of the catalogue it names.
    #[must_use]
    pub const fn known(&self) -> Option<&'static KnownBank> {
        self.known
    }

    /// The id of the bank `owner` gets when it is nobody's yet: derived, so it is found again
    /// after the bank is renamed.
    #[must_use]
    pub fn derived_id(&self, owner: UserId) -> BankId {
        let namespace = Uuid::from(owner);
        let name = format!("banks:institution:{}", self.name.key().as_str());
        BankId::from(Uuid::new_v5(&namespace, name.as_bytes()))
    }
}
