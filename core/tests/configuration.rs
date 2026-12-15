use clap::Parser;
use hyperv_core::config::{Cli, DeploymentConfig};

#[test]
fn executable_explains_the_explicit_startup_modes() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_hyperv-core"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("--local") && help.contains("--config"));
}

#[test]
fn startup_requires_an_explicit_local_or_deployment_choice() {
    assert!(Cli::try_parse_from(["hyperv-core"]).is_err());
    assert!(Cli::try_parse_from(["hyperv-core", "--local", "--config", "network.toml"]).is_err());
    let local = Cli::try_parse_from(["hyperv-core", "--local"]).unwrap();
    assert!(local.local);
    assert!(local.bind.ip().is_loopback());
    local.validate().unwrap();
}

#[test]
fn local_chain_identity_options_apply_only_to_a_spawned_local_chain() {
    let local = Cli::try_parse_from([
        "hyperv-core",
        "--local",
        "--local-key-seed",
        "301",
        "--local-genesis-timestamp",
        "1793000000",
    ])
    .unwrap();
    assert_eq!(local.local_key_seed, Some(301));
    assert_eq!(local.local_genesis_timestamp, Some(1_793_000_000));
    local.validate().unwrap();
    let deployed = Cli::try_parse_from([
        "hyperv-core",
        "--config",
        "network.toml",
        "--local-key-seed",
        "301",
    ])
    .unwrap();
    assert!(deployed.validate().is_err());
}

#[test]
fn local_credentials_cannot_be_exposed_on_a_public_interface() {
    let local = Cli::try_parse_from(["hyperv-core", "--local", "--bind", "0.0.0.0:8080"]).unwrap();
    assert!(local.validate().is_err());
}

#[test]
fn a_fresh_local_chain_cannot_overwrite_an_existing_database() {
    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join("protocol.sqlite");
    let mut local = Cli::try_parse_from(["hyperv-core", "--local"]).unwrap();
    local.database = Some(database.clone());
    local.validate().unwrap();
    let _store = hyperv_core::store::Store::open(&database).unwrap();
    assert!(local.validate().is_err());
}

#[test]
fn configured_deployments_require_a_persistent_journal_path() {
    for database in [
        ":memory:",
        "file::memory:?cache=shared",
        "file:data?mode=memory",
    ] {
        let cli = Cli::try_parse_from([
            "hyperv-core",
            "--config",
            "network.toml",
            "--database",
            database,
        ])
        .unwrap();
        assert!(cli.validate().is_err(), "{database}");
    }
}

#[test]
fn local_mode_uses_the_runtime_checkout_for_anvil() {
    let empty = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_hyperv-core"))
        .current_dir(empty.path())
        .args(["--local", "--bind", "127.0.0.1:0"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot start pinned Anvil"));
}

#[test]
fn a_busy_listener_cannot_start_a_new_chain_or_open_the_journal() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join("protocol.sqlite");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_hyperv-core"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .args([
            "--local",
            "--bind",
            &listener.local_addr().unwrap().to_string(),
            "--database",
        ])
        .arg(&database)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("AddrInUse"));
    assert!(!database.exists());
}

#[test]
fn unusable_participant_ids_are_rejected_at_configuration_time() {
    let mut configuration: DeploymentConfig =
        toml::from_str(include_str!("../../configs/server.example.toml")).unwrap();
    for id in ["not valid", "../participant", &"x".repeat(129)] {
        configuration.participants[0].id = id.into();
        assert!(configuration.validate().is_err(), "{id}");
    }
}

#[test]
fn deployment_configuration_rejects_mainnet_and_empty_identity() {
    let configuration: DeploymentConfig =
        toml::from_str(include_str!("../../configs/server.example.toml")).unwrap();
    configuration.validate().unwrap();
    for chain_id in [1, 137, 0] {
        let mut wrong_chain = configuration.clone();
        wrong_chain.expected_chain_id = chain_id;
        assert!(wrong_chain.validate().is_err());
    }
    let mut wrong_hash = configuration.clone();
    wrong_hash.expected_code_hash = "0x00".into();
    assert!(wrong_hash.validate().is_err());
    let mut wrong_address = configuration.clone();
    wrong_address.contract_address = format!("0x{}", "00".repeat(20));
    assert!(wrong_address.validate().is_err());
    let mut missing_operator = configuration;
    missing_operator.participants.clear();
    assert!(missing_operator.validate().is_err());
}

#[test]
fn deployment_rejects_invalid_rpc_credentials_and_zero_budgets() {
    let configuration: DeploymentConfig =
        toml::from_str(include_str!("../../configs/server.example.toml")).unwrap();
    for endpoint in ["ftp://localhost", "not a URL", "file:///tmp/chain"] {
        let mut invalid = configuration.clone();
        invalid.rpc_url = endpoint.into();
        assert!(invalid.validate().is_err());
    }
    let mut invalid = configuration.clone();
    invalid.confirmation_depth = 0;
    assert!(invalid.validate().is_err());
    let mut invalid = configuration.clone();
    invalid.max_fee_per_gas_wei = "0".into();
    assert!(invalid.validate().is_err());
    let mut invalid = configuration.clone();
    invalid.participants[0].private_key_env = "literal-private-key".into();
    assert!(invalid.validate().is_err());
    let mut invalid = configuration.clone();
    invalid
        .participants
        .push(configuration.participants[0].clone());
    assert!(invalid.validate().is_err());
}

#[test]
fn secrets_are_environment_references_in_toml() {
    let example = include_str!("../../configs/server.example.toml");
    let configuration: DeploymentConfig = toml::from_str(example).unwrap();
    configuration.validate().unwrap();
    assert!(
        configuration
            .participants
            .iter()
            .all(|participant| participant.private_key_env.starts_with("VERACITY_"))
    );
    assert!(format!("{configuration:?}").contains("private_key_env"));
}
