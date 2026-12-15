//! Which bank a package goes in: the pure half of the allocator.
//!
//! The half that reads and writes — what is recorded, what the catalog holds — is
//! [`crate::Installer::ensure_bank`]. This is the decision, apart so it can be tested over a set.

use std::collections::BTreeSet;

/// The first free bank at or after `wanted`, wrapping, or `None` when every one is held.
///
/// **Never bank 0**, which is the machine's own and holds no package by any road — see
/// `Bank 0 is the machine's own`. Nothing derived can land there either
/// ([`km_kmpkg::PackageMeta::suggested_bank`] returns 1 to `MAX_BANK`), and
/// [`km_songcode::SongCode::in_bank`] would refuse the number even if something did, so this
/// function, the book and the catalog agree without any of them knowing about the others.
///
/// **Probing from `wanted` rather than scanning from the bottom**, and the reason is not tidiness. A
/// package that loses a tie lands *beside* where every other machine puts it rather than at the far
/// end of the range, so the book printed from the file is wrong by one thousand rather than by
/// wherever the range happened to be empty.
///
/// Pure, and that is why it exists apart from [`crate::Installer::ensure_bank`]: the allocator once
/// lived inside a type that needed an audio device to build, and went in with no test at all.
pub fn choose_bank(wanted: u16, taken: &BTreeSet<u16>) -> Option<u16> {
    // `wanted` is clamped rather than trusted: it comes from a manifest by way of `wanted_bank`,
    // which already refuses an out-of-range value, but a caller that got that wrong should probe
    // from somewhere real rather than skip most of the range.
    let start = wanted.clamp(1, km_songcode::MAX_BANK);
    (0..km_songcode::MAX_BANK)
        .map(|step| (start - 1 + step) % km_songcode::MAX_BANK + 1)
        .find(|bank| !taken.contains(bank))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(banks: &[u16]) -> BTreeSet<u16> {
        banks.iter().copied().collect()
    }

    /// A package that asks for a free bank gets it, which is the case that makes numbers the same
    /// on every machine.
    #[test]
    fn a_free_bank_is_given_to_whoever_asks_for_it() {
        assert_eq!(choose_bank(831, &held(&[])), Some(831));
        assert_eq!(choose_bank(831, &held(&[1, 2, 611])), Some(831));
    }

    /// A tie sends the loser to the *next* bank, not to the bottom of the range.
    #[test]
    fn a_taken_bank_probes_forward_rather_than_falling_to_the_lowest_free() {
        assert_eq!(choose_bank(500, &held(&[500])), Some(501));
        assert_eq!(choose_bank(500, &held(&[500, 501, 502])), Some(503));
        // The point of probing: bank 1 is free throughout and is deliberately not the answer.
        assert!(!held(&[500, 501, 502]).contains(&1));
    }

    #[test]
    fn probing_wraps_round_the_end_of_the_range() {
        let taken = held(&[km_songcode::MAX_BANK]);
        assert_eq!(choose_bank(km_songcode::MAX_BANK, &taken), Some(1));
    }

    /// Bank 0 is the machine's own and nothing here may hand it out.
    ///
    /// Asserted over the whole range rather than for one input, because the failure would be a
    /// silent one: a package would simply be sitting on the three-digit numbers.
    #[test]
    fn bank_zero_is_never_given_out_however_full_the_machine_is() {
        let everything: BTreeSet<u16> = (1..km_songcode::MAX_BANK).collect();
        assert_eq!(
            choose_bank(1, &everything),
            Some(km_songcode::MAX_BANK),
            "the last free bank is found by wrapping, and it is not 0"
        );
        for wanted in [0, 1, 500, km_songcode::MAX_BANK] {
            let chosen = choose_bank(wanted, &held(&[])).expect("a bank");
            assert_ne!(chosen, 0, "wanted {wanted}");
        }
    }

    /// Every assignable bank held is the one refusal left, and the count is what the message says.
    #[test]
    fn a_machine_holding_every_assignable_bank_has_none_to_give() {
        let full: BTreeSet<u16> = (1..=km_songcode::MAX_BANK).collect();
        assert_eq!(full.len(), usize::from(km_songcode::MAX_BANK));
        assert_eq!(choose_bank(1, &full), None);
        assert_eq!(choose_bank(742, &full), None);
        // ...and bank 0 being free is not a way out: it is not this function's to give.
        assert!(!full.contains(&0));
    }

    /// The two halves agree: what a package asks for is what it is given on an empty machine.
    ///
    /// This is the property that was broken — the book derived a bank from the id and the machine
    /// did not — so it is worth pinning end to end rather than trusting the two call sites to stay
    /// in step.
    #[test]
    fn what_a_package_asks_for_is_what_an_empty_machine_gives_it() {
        for id in ["brasil-vol1", "brasil-vol2", "ingles", "a", ""] {
            let meta = km_kmpkg::PackageMeta {
                id: id.to_owned(),
                name: id.to_owned(),
                version: "1.0.0".to_owned(),
                publisher: None,
                created: None,
                volume: None,
            };
            assert_eq!(
                choose_bank(meta.wanted_bank(), &held(&[])),
                Some(meta.wanted_bank()),
                "id {id:?}"
            );
        }
    }
}
