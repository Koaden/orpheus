use orpheus_application::Problem;
use serde_json::json;

use super::{Failure, playlist_id, track_id};

fn sent(failure: &Failure) -> serde_json::Value {
    serde_json::to_value(failure).expect("a failure is JSON")
}

#[test]
fn a_failure_is_told_as_a_code_and_a_detail() {
    let failure = Failure::new(Problem::Other, "disk full");

    let expected = json!({ "code": Problem::Other.code(), "detail": "disk full" });
    assert_eq!(expected, sent(&failure));
}

#[test]
fn an_identifier_that_names_nothing_is_gone() {
    let refused = [
        track_id("elsewhere").err(),
        playlist_id(String::new()).err(),
    ];

    for failure in refused {
        let code = failure.map(|failure| sent(&failure)["code"].clone());
        assert_eq!(Some(json!(Problem::Gone.code())), code);
    }
}
