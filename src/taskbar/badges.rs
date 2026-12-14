//! How many notifications an app has that the person hasn't seen: counted
//! from the ones the notch already mirrors, until they go away in Windows
//! or the app is brought to the front.

use std::collections::HashMap;

use crate::notifications::store::NotifItem;

/// The highest number a badge spells out.
const MAX_SHOWN: usize = 99;

#[derive(Default)]
pub struct Badges {
    /// (notification, its app's id in lower case).
    items: HashMap<u32, String>,
    seen: HashMap<u32, String>,
}

impl Badges {
    /// Windows' notifications changed.
    pub fn update(&mut self, all: &[NotifItem]) {
        self.items = all.iter().filter(|n| !n.aumid.is_empty()).map(|n| (n.id, n.aumid.to_lowercase())).collect();
        self.seen.retain(|id, app| self.items.get(id) == Some(app));
    }

    /// The app with these ids (lower case) is in front: all of its are seen.
    pub fn saw(&mut self, app_ids: &[String]) {
        self.seen.extend(self.items.iter().filter(|(_, a)| app_ids.contains(a)).map(|(id, a)| (*id, a.clone())));
    }

    pub fn count(&self, app_ids: &[String]) -> usize {
        self.items.iter().filter(|(id, a)| self.seen.get(*id) != Some(*a) && app_ids.contains(a)).count()
    }
}

/// What a badge says; nothing for none.
pub fn label(n: usize) -> Option<String> {
    match n {
        0 => None,
        n if n > MAX_SHOWN => Some(format!("{MAX_SHOWN}+")),
        n => Some(n.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u32, aumid: &str) -> NotifItem {
        NotifItem { id, aumid: aumid.into(), app: String::new(), title: String::new(), body: String::new(), at_ms: 0 }
    }

    #[test]
    fn unseen_notifications_are_counted_per_app_in_any_case() {
        let mut b = Badges::default();
        b.update(&[note(1, "Chat.App!Main"), note(2, "chat.app!main"), note(3, "Mail")]);
        let chat = ["chat.app!main".to_string()];
        assert_eq!((b.count(&chat), b.count(&["mail".into()]), b.count(&["x".into()])), (2, 1, 0));
        // Opening it clears them; a new one counts from one again.
        b.saw(&chat);
        assert_eq!(b.count(&chat), 0);
        b.update(&[note(1, "chat.app!main"), note(4, "chat.app!main")]);
        assert_eq!(b.count(&chat), 1);
        b.update(&[]);
        assert_eq!(b.count(&chat), 0);
    }

    #[test]
    fn a_badge_stays_short() {
        assert_eq!(label(0), None);
        assert_eq!(label(7).as_deref(), Some("7"));
        assert_eq!(label(250).as_deref(), Some("99+"));
    }

    #[test]
    fn reused_windows_ids_do_not_hide_another_apps_notification() {
        let mut b = Badges::default();
        b.update(&[note(7, "mail")]);
        b.saw(&["mail".into()]);
        b.update(&[note(7, "chat")]);
        assert_eq!(b.count(&["chat".into()]), 1);
    }

    #[test]
    fn duplicate_records_and_aliases_do_not_inflate_badges() {
        let mut b = Badges::default();
        b.update(&[note(1, "Mail"), note(1, "MAIL"), note(2, "mail")]);
        assert_eq!(b.count(&["mail".into(), "mail".into()]), 2);
    }

    #[test]
    fn unknown_app_ids_do_not_match_an_empty_window_id() {
        let mut b = Badges::default();
        b.update(&[note(1, ""), note(2, "Mail")]);
        assert_eq!(b.count(&["".into(), "mail".into()]), 1);
        b.saw(&["".into()]);
        assert_eq!(b.count(&["mail".into()]), 1);
    }
}
