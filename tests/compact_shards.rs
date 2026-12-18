//! `CompactResponse.shards`: present for a sharded index, empty otherwise.

use graphann::CompactResponse;

#[test]
fn shards_parse_for_a_sharded_index() {
    let got: CompactResponse = serde_json::from_value(serde_json::json!({
        "index_id": "i1", "status": "compacting", "shards": ["i1#1", "i1#2"]
    }))
    .unwrap();
    assert_eq!(got.shards, vec!["i1#1", "i1#2"]);
}

#[test]
fn shards_default_to_empty_for_a_single_shard_index() {
    let got: CompactResponse =
        serde_json::from_value(serde_json::json!({"index_id": "i1", "status": "compacting"}))
            .unwrap();
    assert!(got.shards.is_empty());
}
