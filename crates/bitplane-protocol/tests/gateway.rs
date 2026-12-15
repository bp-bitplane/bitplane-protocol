use bitplane_protocol::{
    ClientInfo,
    gateway::{
        GatewayHelloParams, GatewayHelloResult, GatewayHost, GatewayHosts,
        GatewayHostsRestartParams, GatewayHostsSetIconParams, GatewayInfo, GatewayMode,
        HostErrorPhase, HostRun, HostStatus, HostTransport,
    },
    hello::overlap,
    subcommand::{StatusLine, VersionLine},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(
    value: T,
    wire: Value,
) {
    assert_eq!(serde_json::to_value(&value).unwrap(), wire);
    assert_eq!(serde_json::from_value::<T>(wire).unwrap(), value);
}

#[test]
fn gateway_hello_round_trips() {
    round_trip(
        GatewayHelloParams {
            protocol_version: 1,
            min_protocol_version: 1,
            client: ClientInfo {
                name: "bitplane-cc".into(),
                version: "0.2.0".into(),
            },
        },
        json!({
            "protocolVersion": 1,
            "minProtocolVersion": 1,
            "client": {"name": "bitplane-cc", "version": "0.2.0"},
        }),
    );
    round_trip(
        GatewayHelloResult {
            protocol_version: 1,
            gateway: GatewayInfo {
                name: "bpg-server".into(),
                version: "0.1.0".into(),
                instance: "abc".into(),
                mode: GatewayMode::OnDemand,
            },
            daemon_version: "0.3.0".into(),
        },
        json!({
            "protocolVersion": 1,
            "gateway": {"name": "bpg-server", "version": "0.1.0", "instance": "abc", "mode": "onDemand"},
            "daemonVersion": "0.3.0",
        }),
    );
}

#[test]
fn the_host_list_round_trips_with_every_status() {
    round_trip(
        GatewayHosts {
            hosts: vec![
                GatewayHost {
                    id: "local".into(),
                    run: HostRun::Gateway,
                    transport: HostTransport::Local,
                    status: HostStatus::Ready,
                    icon: Some("laptop".into()),
                    saved_icon: None,
                },
                GatewayHost {
                    id: "a".into(),
                    run: HostRun::User,
                    transport: HostTransport::System,
                    status: HostStatus::Idle,
                    icon: None,
                    saved_icon: None,
                },
                GatewayHost {
                    id: "b".into(),
                    run: HostRun::User,
                    transport: HostTransport::System,
                    status: HostStatus::Connecting,
                    icon: None,
                    saved_icon: None,
                },
                GatewayHost {
                    id: "c".into(),
                    run: HostRun::User,
                    transport: HostTransport::System,
                    status: HostStatus::Restarting,
                    icon: None,
                    saved_icon: None,
                },
                GatewayHost {
                    id: "d".into(),
                    run: HostRun::User,
                    transport: HostTransport::System,
                    status: HostStatus::Error {
                        phase: HostErrorPhase::Ssh,
                        message: "Permission denied".into(),
                    },
                    icon: None,
                    saved_icon: None,
                },
            ],
            pending_restart: None,
        },
        json!({
            "hosts": [
                {"id": "local", "run": "gateway", "transport": "local", "status": {"state": "ready"}, "icon": "laptop"},
                {"id": "a", "run": "user", "transport": "system", "status": {"state": "idle"}},
                {"id": "b", "run": "user", "transport": "system", "status": {"state": "connecting"}},
                {"id": "c", "run": "user", "transport": "system", "status": {"state": "restarting"}},
                {"id": "d", "run": "user", "transport": "system", "status": {"state": "error", "phase": "ssh", "message": "Permission denied"}},
            ],
        }),
    );
}

#[test]
fn every_error_phase_has_its_wire_name() {
    for (phase, name) in [
        (HostErrorPhase::Ssh, "ssh"),
        (HostErrorPhase::Bridge, "bridge"),
        (HostErrorPhase::Install, "install"),
        (HostErrorPhase::Shutdown, "shutdown"),
        (HostErrorPhase::Owned, "owned"),
    ] {
        round_trip(phase, json!(name));
    }
}

#[test]
fn values_from_a_newer_peer_decode_as_unknown() {
    assert_eq!(
        serde_json::from_value::<HostStatus>(json!({"state": "sleeping"})).unwrap(),
        HostStatus::Unknown
    );
    assert_eq!(
        serde_json::from_value::<HostErrorPhase>(json!("dns")).unwrap(),
        HostErrorPhase::Unknown
    );
    assert_eq!(
        serde_json::from_value::<HostRun>(json!("cloud")).unwrap(),
        HostRun::Unknown
    );
    assert_eq!(
        serde_json::from_value::<HostTransport>(json!("mosh")).unwrap(),
        HostTransport::Unknown
    );
    assert_eq!(
        serde_json::from_value::<GatewayMode>(json!("service")).unwrap(),
        GatewayMode::Unknown
    );
}

#[test]
fn compatibility_is_overlapping_ranges() {
    assert_eq!(overlap((1, 3), (2, 5)), Some(3));
    assert_eq!(overlap((2, 5), (1, 3)), Some(3));
    assert_eq!(overlap((1, 1), (1, 1)), Some(1));
    assert_eq!(overlap((1, 1), (2, 2)), None);
}

#[test]
fn the_daemon_hello_client_has_no_via() {
    let client: ClientInfo =
        serde_json::from_value(json!({"name": "c", "version": "1", "via": "bpg-server"})).unwrap();
    assert_eq!(
        serde_json::to_value(client).unwrap(),
        json!({"name": "c", "version": "1"})
    );
}

#[test]
fn the_subcommand_lines_round_trip() {
    round_trip(
        VersionLine {
            name: "bitplane-sessiond".into(),
            version: "0.2.0".into(),
            protocol_version: 1,
            min_protocol_version: 1,
        },
        json!({"name": "bitplane-sessiond", "version": "0.2.0", "protocolVersion": 1, "minProtocolVersion": 1}),
    );
    round_trip(
        StatusLine {
            sessions: 3,
            busy_agents: 1,
        },
        json!({"sessions": 3, "busyAgents": 1}),
    );
}

#[test]
fn restart_params_round_trip_with_and_without_update() {
    round_trip(
        GatewayHostsRestartParams {
            id: "local".into(),
            update: None,
        },
        json!({"id": "local"}),
    );
    round_trip(
        GatewayHostsRestartParams {
            id: "work".into(),
            update: Some(true),
        },
        json!({"id": "work", "update": true}),
    );
}

#[test]
fn a_saved_icon_and_a_pending_restart_round_trip() {
    round_trip(
        GatewayHosts {
            hosts: vec![
                GatewayHost {
                    id: "local".into(),
                    run: HostRun::Gateway,
                    transport: HostTransport::Local,
                    status: HostStatus::Ready,
                    icon: Some("laptop".into()),
                    saved_icon: Some("bug".into()),
                },
                GatewayHost {
                    id: "a".into(),
                    run: HostRun::User,
                    transport: HostTransport::System,
                    status: HostStatus::Ready,
                    icon: Some("cpu".into()),
                    saved_icon: Some(String::new()),
                },
            ],
            pending_restart: Some(true),
        },
        json!({
            "hosts": [
                {"id": "local", "run": "gateway", "transport": "local", "status": {"state": "ready"}, "icon": "laptop", "savedIcon": "bug"},
                {"id": "a", "run": "user", "transport": "system", "status": {"state": "ready"}, "icon": "cpu", "savedIcon": ""},
            ],
            "pendingRestart": true,
        }),
    );
}

#[test]
fn set_icon_params_round_trip_with_and_without_an_icon() {
    round_trip(
        GatewayHostsSetIconParams {
            id: "local".into(),
            icon: Some("letter-k".into()),
        },
        json!({"id": "local", "icon": "letter-k"}),
    );
    round_trip(
        GatewayHostsSetIconParams {
            id: "local".into(),
            icon: None,
        },
        json!({"id": "local"}),
    );
}
