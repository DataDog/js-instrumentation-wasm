use std::collections::HashMap;

use swc_ecma_ast::{Ident, IdentName};

use super::character_tracker::CharacterTracker;

pub struct IdentifierTracker {
    desired_identifier_availability: HashMap<String, bool>,
    tracker: CharacterTracker,
}

impl IdentifierTracker {
    pub fn new(desired_identifiers: Vec<&str>) -> IdentifierTracker {
        let mut tracker = IdentifierTracker {
            desired_identifier_availability: HashMap::new(),
            tracker: CharacterTracker::new(),
        };

        for desired_identifier in desired_identifiers {
            tracker
                .desired_identifier_availability
                .insert(desired_identifier.into(), true);
        }

        tracker
    }

    pub fn add_ident(self: &mut Self, identifier: &Ident) {
        let string: &str = identifier.sym.as_str();
        self.update_desired_identifier_availability(string);
        self.tracker.add(string);
    }

    pub fn add_ident_name(self: &mut Self, identifier: &IdentName) {
        let string: &str = identifier.sym.as_str();
        self.update_desired_identifier_availability(string);
        self.tracker.add(string);
    }

    pub fn new_unused_identifier(self: &mut Self, desired_identifier: &str) -> String {
        match self.desired_identifier_availability.get(desired_identifier) {
            Some(true) => {
                self.update_desired_identifier_availability(desired_identifier);
                self.tracker.add(desired_identifier);
                return desired_identifier.into();
            }
            _ => {}
        };

        // Generate a new, unused identifier. We do this by selecting a character which is
        // known not to appear at the end of any identifier of a certain length, and then
        // generating an identifier with that length which ends in the selected character.
        let (unused_char, position) = self.tracker.first_unused_character();
        let unused_identifier = format!("{}{}", "D".repeat(position), unused_char);

        // Record the fact that we used this identifier, so we won't try to reuse it if this
        // function is called again.
        self.update_desired_identifier_availability(&unused_identifier);
        self.tracker.add(&unused_identifier);

        unused_identifier
    }

    fn update_desired_identifier_availability(self: &mut Self, string: &str) {
        match self.desired_identifier_availability.get(string) {
            Some(true) => {
                self.desired_identifier_availability
                    .insert(string.into(), false);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use swc_common::DUMMY_SP;

    use super::*;

    fn ident(name: &str) -> Ident {
        Ident::new_no_ctxt(name.into(), DUMMY_SP)
    }

    #[test]
    fn does_not_collide_with_allocated_desired_identifier() {
        let mut tracker = IdentifierTracker::new(vec!["$", "D"]);
        for name in ["$", "A", "B", "C"] {
            tracker.add_ident(&ident(name));
        }

        let dictionary = tracker.new_unused_identifier("D");
        let helper = tracker.new_unused_identifier("$");

        assert_eq!(dictionary, "D");
        assert_eq!(helper, "E");
        assert_ne!(dictionary, helper);
    }

    #[test]
    fn does_not_return_same_desired_identifier_twice() {
        let mut tracker = IdentifierTracker::new(vec!["D"]);

        let first = tracker.new_unused_identifier("D");
        let second = tracker.new_unused_identifier("D");

        assert_eq!(first, "D");
        assert_ne!(first, second);
    }

    #[test]
    fn generated_identifier_marks_matching_desired_identifier_unavailable() {
        let mut tracker = IdentifierTracker::new(vec!["$", "D"]);
        tracker.add_ident(&ident("D"));
        for ch in ('A'..='Z').chain('a'..='z') {
            tracker.add_ident(&ident(&ch.to_string()));
        }

        let dictionary = tracker.new_unused_identifier("D");
        let helper = tracker.new_unused_identifier("$");

        assert_eq!(dictionary, "$");
        assert_ne!(dictionary, helper);
    }
}
