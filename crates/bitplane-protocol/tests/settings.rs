use bitplane_protocol::settings::{
    CaptureStatus, FileStatus, SettingValue, SettingsOp, SettingsSetParams, SettingsSummary,
    WarningKind,
};
use bitplane_protocol::{ErrorCode, HelloResult, method};
use serde_json::json;

#[test]
fn settings_methods_live_at_the_root() {
    assert_eq!(method::SETTINGS_GET, "settings.get");
    assert_eq!(method::SETTINGS_SET, "settings.set");
}

#[test]
fn set_ops_carry_typed_values_and_removals() {
    let params: SettingsSetParams = serde_json::from_value(json!({
        "revision": "abc",
        "ops": [
            {"op": "set", "path": ["capture", "timeout_secs"], "value": 30},
            {"op": "set", "path": ["capture", "enabled"], "value": true},
            {"op": "set", "path": ["agent", "claude", "env", "FOO"], "value": false},
            {"op": "set", "path": ["env", "PATH"], "value": "/opt/bin:${PATH}"},
            {"op": "remove", "path": ["env", "BAR"]},
        ],
    }))
    .unwrap();

    assert_eq!(params.revision.as_deref(), Some("abc"));
    assert_eq!(
        params.ops,
        vec![
            SettingsOp::Set {
                path: vec!["capture".into(), "timeout_secs".into()],
                value: SettingValue::Integer(30),
            },
            SettingsOp::Set {
                path: vec!["capture".into(), "enabled".into()],
                value: SettingValue::Boolean(true),
            },
            SettingsOp::Set {
                path: vec!["agent".into(), "claude".into(), "env".into(), "FOO".into()],
                value: SettingValue::Boolean(false),
            },
            SettingsOp::Set {
                path: vec!["env".into(), "PATH".into()],
                value: SettingValue::String("/opt/bin:${PATH}".into()),
            },
            SettingsOp::Remove {
                path: vec!["env".into(), "BAR".into()],
            },
        ]
    );
}

#[test]
fn a_missing_file_is_written_against_a_null_revision() {
    let params: SettingsSetParams =
        serde_json::from_value(json!({"revision": null, "ops": []})).unwrap();
    assert_eq!(params.revision, None);
    assert_eq!(
        serde_json::to_value(&params).unwrap(),
        json!({"revision": null, "ops": []})
    );
}

#[test]
fn file_statuses_are_strings_or_tagged_objects() {
    let cases = [
        (FileStatus::Ok, json!("ok")),
        (FileStatus::Missing, json!("missing")),
        (
            FileStatus::Invalid {
                message: "expected `=`".into(),
                line: 3,
                col: 5,
            },
            json!({"invalid": {"message": "expected `=`", "line": 3, "col": 5}}),
        ),
        (
            FileStatus::Unreadable {
                message: "permission denied".into(),
            },
            json!({"unreadable": {"message": "permission denied"}}),
        ),
        (
            FileStatus::NewerVersion { version: 2 },
            json!({"newerVersion": {"version": 2}}),
        ),
    ];
    for (status, value) in cases {
        assert_eq!(serde_json::to_value(&status).unwrap(), value);
        assert_eq!(serde_json::from_value::<FileStatus>(value).unwrap(), status);
    }
}

#[test]
fn unknown_file_statuses_decode_as_unknown() {
    for value in [json!("fromTheFuture"), json!({"fromTheFuture": {}})] {
        assert_eq!(
            serde_json::from_value::<FileStatus>(value).unwrap(),
            FileStatus::Unknown
        );
    }
}

#[test]
fn capture_statuses_name_a_failure_reason() {
    let cases = [
        (CaptureStatus::Ok, json!("ok")),
        (CaptureStatus::Disabled, json!("disabled")),
        (
            CaptureStatus::Failed("timed out after 10s".into()),
            json!({"failed": "timed out after 10s"}),
        ),
    ];
    for (status, value) in cases {
        assert_eq!(serde_json::to_value(&status).unwrap(), value);
        assert_eq!(
            serde_json::from_value::<CaptureStatus>(value).unwrap(),
            status
        );
    }
    assert_eq!(
        serde_json::from_value::<CaptureStatus>(json!("later")).unwrap(),
        CaptureStatus::Unknown
    );
}

#[test]
fn a_full_settings_reply_round_trips() {
    let value = json!({
        "path": "/home/u/.config/bitplane/sessiond/settings.toml",
        "revision": "r2",
        "file": {
            "status": "ok",
            "document": {"version": 1, "env": {"FOO": "x", "GONE": false}},
        },
        "loaded": {"revision": "r1", "status": "ok", "warnings": []},
        "pendingRestart": true,
        "effective": {
            "env": {},
            "agentClaudeEnv": {},
            "claudeCommand": {"path": "/usr/local/bin/claude", "source": "path"},
            "shell": {"path": "/bin/zsh", "source": "fallback"},
            "capture": {"enabled": true, "timeoutSecs": 10, "status": "ok"},
        },
        "next": {
            "env": {"FOO": "x", "GONE": null},
            "agentClaudeEnv": {},
            "claudeCommand": {"path": null, "source": "path"},
            "shell": {"path": "/bin/zsh", "source": "fallback"},
            "capture": {"enabled": true, "timeoutSecs": 10, "status": "ok"},
            "warnings": [
                {"path": ["env", "TERM"], "kind": "protectedVariable", "message": "TERM is set by the daemon"},
            ],
        },
    });

    let settings: bitplane_protocol::settings::Settings =
        serde_json::from_value(value.clone()).unwrap();

    assert!(settings.pending_restart);
    assert_eq!(settings.next.env["GONE"], None);
    assert_eq!(
        settings.next.warnings[0].kind,
        WarningKind::ProtectedVariable
    );
    assert_eq!(serde_json::to_value(&settings).unwrap(), value);
}

#[test]
fn unknown_warning_kinds_decode_as_unknown() {
    assert_eq!(
        serde_json::from_value::<WarningKind>(json!("somethingNew")).unwrap(),
        WarningKind::Unknown
    );
}

#[test]
fn hello_carries_a_settings_summary() {
    let value = json!({
        "protocolVersion": 1,
        "daemon": {"name": "bitplane-sessiond", "version": "0.1.0", "instance": "i"},
        "capabilities": [],
        "settings": {"error": "line 3: expected `=`", "captureError": "timed out", "warnings": 2},
    });

    let hello: HelloResult = serde_json::from_value(value.clone()).unwrap();

    assert_eq!(
        hello.settings,
        SettingsSummary {
            error: Some("line 3: expected `=`".into()),
            capture_error: Some("timed out".into()),
            warnings: 2,
        }
    );
    assert_eq!(serde_json::to_value(&hello).unwrap(), value);
}

#[test]
fn a_hello_from_an_older_daemon_has_an_empty_settings_summary() {
    let hello: HelloResult = serde_json::from_value(json!({
        "protocolVersion": 1,
        "daemon": {"name": "bitplane-sessiond", "version": "0.1.0", "instance": "i"},
        "capabilities": [],
    }))
    .unwrap();
    assert_eq!(hello.settings, SettingsSummary::default());
}

#[test]
fn settings_error_codes_are_named() {
    for (code, name) in [
        (ErrorCode::SettingsChanged, "SETTINGS_CHANGED"),
        (ErrorCode::SettingsInvalid, "SETTINGS_INVALID"),
    ] {
        assert_eq!(serde_json::to_value(code).unwrap(), json!(name));
        assert_eq!(
            serde_json::from_value::<ErrorCode>(json!(name)).unwrap(),
            code
        );
    }
}
