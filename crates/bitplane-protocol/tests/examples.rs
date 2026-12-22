//! `test-vectors/messages/<method>.json` holds the docs' examples: every
//! method has some, and each one round-trips through the method's types.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use bitplane_protocol::method::{self, Direction, Visitor};
use bitplane_protocol::{ErrorCode, Method, RpcError};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

/// Any request can get these, whatever its method.
const ANY_REQUEST: &[ErrorCode] = &[ErrorCode::HelloRequired, ErrorCode::ModuleUnavailable];

#[test]
fn every_method_has_examples_and_no_file_is_stray() {
    let files: BTreeSet<String> = std::fs::read_dir(dir())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    let expected: BTreeSet<String> = method::ALL
        .iter()
        .map(|name| format!("{name}.json"))
        .collect();
    assert_eq!(files, expected);
}

#[test]
fn every_example_round_trips_through_its_types() {
    method::visit(&mut Check);
}

struct Check;

impl Visitor for Check {
    fn visit<M: Method>(&mut self) {
        let path = dir().join(format!("{}.json", M::NAME));
        let examples: Vec<Value> =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(!examples.is_empty(), "{}: no examples", M::NAME);
        for example in &examples {
            let at = format!(
                "{} / {}",
                M::NAME,
                example["title"].as_str().expect("a title")
            );
            match M::DIRECTION {
                Direction::Request => request::<M>(example, &at),
                Direction::Notification => message::<M>(&example["notification"], &at),
                Direction::Event => message::<M>(&example["event"], &at),
            }
        }
    }
}

fn request<M: Method>(example: &Value, at: &str) {
    let request = &example["request"];
    let response = &example["response"];
    assert!(request.get("id").is_some(), "{at}: a request has an id");
    assert_eq!(
        response["id"], request["id"],
        "{at}: the response answers the request"
    );
    assert_eq!(response["jsonrpc"], "2.0", "{at}: jsonrpc");
    message::<M>(request, at);
    match (response.get("result"), response.get("error")) {
        (Some(result), None) => round_trip::<M::Result>(result, &format!("{at}: result")),
        (None, Some(error)) => {
            round_trip::<RpcError>(error, &format!("{at}: error"));
            let error: RpcError = serde_json::from_value(error.clone()).unwrap();
            if let Some(code) = error.protocol_code() {
                assert!(
                    M::ERRORS.contains(&code) || ANY_REQUEST.contains(&code),
                    "{at}: {code:?} is not one of the method's errors"
                );
            }
        }
        _ => panic!("{at}: a response holds exactly one of result and error"),
    }
}

fn message<M: Method>(message: &Value, at: &str) {
    assert_eq!(message["jsonrpc"], "2.0", "{at}: jsonrpc");
    assert_eq!(message["method"], M::NAME, "{at}: method");
    if M::DIRECTION != Direction::Request {
        assert!(
            message.get("id").is_none(),
            "{at}: only requests have an id"
        );
    }
    match message.get("params") {
        Some(params) => round_trip::<M::Params>(params, &format!("{at}: params")),
        None => assert!(
            std::any::TypeId::of::<M::Params>() == std::any::TypeId::of::<()>(),
            "{at}: params missing"
        ),
    }
}

fn round_trip<T: Serialize + DeserializeOwned + 'static>(value: &Value, at: &str) {
    assert!(
        std::any::TypeId::of::<T>() != std::any::TypeId::of::<()>(),
        "{at}: the method takes none"
    );
    let decoded: T = serde_json::from_value(value.clone())
        .unwrap_or_else(|error| panic!("{at}: does not decode: {error}"));
    assert_eq!(
        &serde_json::to_value(decoded).unwrap(),
        value,
        "{at}: does not survive a round trip"
    );
}

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-vectors/messages")
}
