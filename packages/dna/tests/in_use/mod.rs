//! Names the view of a request, as somebody does who works in the only view of a store. DNA picks none by itself
//! (store#R1214).

use dna::{api, store::Store};
use serde_json::{json, Value};

/// The same request, in the only view of the store when it has one, and when the request needs one and names none.
pub fn in_the_only_view(store: &dyn Store, mut request: Value, now: i64) -> Value {
    const NEEDS: [&str; 6] = ["capture", "post", "edit", "remove", "drop", "result"];
    let sets_up = |request: &Value| {
        let datums = request["datums"].as_array().into_iter().flatten();
        datums.into_iter().any(|one| one["connects"]["type"] == "view")
    };
    let needs = NEEDS.iter().any(|one| request["do"] == *one);
    if !needs || !request["view"].is_null() || !request["fixed_view"].is_null() || sets_up(&request) {
        return request;
    }
    let views: api::Request = serde_json::from_value(json!({ "do": "views" })).unwrap();
    let views = api::read(store, &views, now).unwrap();
    if let Some([one]) = views["views"].as_array().map(Vec::as_slice) {
        request["view"] = one["id"].clone();
    }
    request
}
