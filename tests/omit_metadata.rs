//! `SearchFilter.omit_metadata` serialisation, mirroring `omit_text`.

use graphann::SearchFilter;

#[test]
fn omit_metadata_serialises_true_when_set() {
    let wire = serde_json::to_value(SearchFilter {
        omit_metadata: true,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(wire["omit_metadata"], true);
}

#[test]
fn omit_metadata_is_false_by_default() {
    let wire = serde_json::to_value(SearchFilter::default()).unwrap();
    assert_eq!(wire["omit_metadata"], false);
}
