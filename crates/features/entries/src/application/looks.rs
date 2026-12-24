//! How an item looks: its icon and its color.

use muninn_core::color::Color;
use muninn_core::icon::Icon;

use super::{ItemBook, ItemEdit, ItemRefusal, ItemRepository};
use crate::domain::{ItemEvent, ItemProfile};

impl<R: ItemRepository> ItemBook<R> {
    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such item or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: ItemEdit<R::Kind>,
        icon: Option<Icon>,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let current = self.current(edit).await?;
        let changed = (current.profile().icon() != icon).then_some(icon);
        match changed {
            Some(icon) => self.record(current, ItemEvent::IconChanged(icon)).await,
            None => Ok(current.into_profile()),
        }
    }

    /// Another color, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such item or it changed meanwhile.
    pub async fn change_color(
        &self,
        edit: ItemEdit<R::Kind>,
        color: Option<Color>,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let current = self.current(edit).await?;
        let changed = (current.profile().color() != color).then_some(color);
        match changed {
            Some(color) => self.record(current, ItemEvent::ColorChanged(color)).await,
            None => Ok(current.into_profile()),
        }
    }
}
