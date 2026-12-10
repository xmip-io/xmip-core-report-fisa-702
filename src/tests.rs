use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Regulations, Tally};

use crate::Fisa702;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(Fisa702))
            .expect("held"),
    );
}

#[test]
fn it_probes_the_four_exposures_and_the_wire_each_cited_in_the_code() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&Fisa702);
    assert!(probed.title().contains("§ 1881a"), "{}", probed.title());
    assert!(
        probed
            .rows()
            .all(|row| row.citation.starts_with("50 U.S.C. § 1881a"))
    );
    // Kept and sealed on the node, and nothing sent unasked; the Send
    // Location's jurisdiction and both wires undeclared.
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 3,
            gap: 2,
            not_applicable: 0
        }
    );
}
