use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

use alloy::{node_bindings::Anvil, signers::local::PrivateKeySigner};
use clap::Parser;
use hyperv_core::{
    api::{AuthConfig, router},
    chain::{ChainClient, ChainConfig},
    config::{Cli, DeploymentConfig},
    protocol::ProtocolService,
    store::Store,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    cli.validate().map_err(io::Error::other)?;
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_writer(std::io::stderr)
        .init();

    // Recovery can broadcast saved transactions. Reserve the API port before
    // starting a local chain or touching a persistent deployment.
    let listener = tokio::net::TcpListener::bind(cli.bind).await?;

    // This handle owns the local node process for the listener's lifetime.
    let mut local_node = None;
    let (chain, auth, operator_id, database) = if cli.local {
        // Resolve both local tools and deployment input in the runtime checkout.
        let executable = std::env::current_dir()?.join(".tools/bin/anvil");
        let mut anvil = Anvil::at(executable)
            .chain_id(31337)
            .args(["--accounts", "18"]);
        if let Some(seed) = cli.local_key_seed {
            anvil = anvil.args(["--mnemonic-seed-unsafe".to_owned(), seed.to_string()]);
        }
        if let Some(timestamp) = cli.local_genesis_timestamp {
            anvil = anvil.args(["--timestamp".to_owned(), timestamp.to_string()]);
        }
        let node = anvil.try_spawn().map_err(|_| {
            io::Error::other("cannot start pinned Anvil; run bash scripts/install-foundry.sh")
        })?;
        let actor_ids = [
            "creator",
            "challenger",
            "juror-1",
            "juror-2",
            "juror-3",
            "juror-4",
            "juror-5",
            "juror-6",
            "juror-7",
            "treasury",
            // Appended so the first ten keep their historical Anvil keys.
            "juror-8",
            "juror-9",
            "juror-10",
            "juror-11",
            "juror-12",
            "juror-13",
            "juror-14",
            "juror-15",
        ];
        if node.keys().len() != actor_ids.len() {
            return Err(
                io::Error::other("Anvil did not provide the expected local accounts").into(),
            );
        }
        let signers: BTreeMap<String, PrivateKeySigner> = actor_ids
            .iter()
            .zip(node.keys())
            .map(|(actor, key)| ((*actor).to_owned(), key.clone().into()))
            .collect();
        let deployment =
            ChainClient::deploy(&node.endpoint(), signers["treasury"].clone(), &cli.artifact)
                .await?;
        let chain = ChainClient::connect(
            ChainConfig {
                rpc_url: node.endpoint(),
                expected_chain_id: 31337,
                contract_address: deployment.contract_address,
                expected_code_hash: deployment.code_hash,
                confirmation_depth: 1,
                max_gas_limit: 3_000_000,
                max_fee_per_gas: 100_000_000_000,
            },
            signers,
        )
        .await?;
        let auth = AuthConfig {
            operator_token: "dev-operator".into(),
            participant_tokens: actor_ids
                .into_iter()
                .map(|actor| (actor.to_owned(), format!("dev-{actor}")))
                .collect(),
        };
        let database = cli.database.clone().unwrap_or_else(|| {
            PathBuf::from(".hyperv/runs")
                .join(uuid::Uuid::new_v4().to_string())
                .join("protocol.sqlite")
        });
        tracing::info!(event = "protocol.local.started", rpc_endpoint = %node.endpoint(), "isolated local chain; development credentials only");
        local_node = Some(node);
        (chain, auth, "treasury".to_owned(), database)
    } else {
        let configuration_path = cli
            .config
            .as_ref()
            .ok_or_else(|| io::Error::other("deployment configuration is required"))?;
        let configuration: DeploymentConfig =
            toml::from_str(&std::fs::read_to_string(configuration_path)?)?;
        configuration.validate().map_err(io::Error::other)?;
        let mut signers = BTreeMap::new();
        let mut participant_tokens = BTreeMap::new();
        for participant in &configuration.participants {
            let secret = read_secret(&participant.private_key_env)?;
            let signer: PrivateKeySigner = secret.parse().map_err(|_| {
                io::Error::other(format!("invalid signer in {}", participant.private_key_env))
            })?;
            signers.insert(participant.id.clone(), signer);
            participant_tokens.insert(participant.id.clone(), read_secret(&participant.token_env)?);
        }
        let auth = AuthConfig {
            operator_token: read_secret(&configuration.operator_token_env)?,
            participant_tokens,
        };
        let chain = ChainClient::connect(
            ChainConfig {
                rpc_url: configuration.rpc_url,
                expected_chain_id: configuration.expected_chain_id,
                contract_address: configuration.contract_address.parse()?,
                expected_code_hash: configuration.expected_code_hash.parse()?,
                confirmation_depth: configuration.confirmation_depth,
                max_gas_limit: configuration.max_gas_limit,
                max_fee_per_gas: configuration.max_fee_per_gas_wei.parse()?,
            },
            signers,
        )
        .await?;
        (
            chain,
            auth,
            configuration.operator_id,
            match cli.database {
                Some(path) => path,
                None => default_database(Path::new(".hyperv"))?,
            },
        )
    };

    auth.validate()?;
    let service = ProtocolService::new(chain, Store::open(&database)?, operator_id)?;
    service.recover_pending().await?;
    let identity = service.identity().await;
    // Local orchestration discovers exact listeners without scraping log text.
    // Only local mode owns the Anvil node.
    if let Some(node) = local_node.as_ref() {
        println!(
            "{}",
            serde_json::json!({
                "api_url": format!("http://{}", listener.local_addr()?),
                "rpc_url": node.endpoint(),
                "deployment": identity,
                "participant_ids": auth.participant_tokens.keys().collect::<Vec<_>>(),
            })
        );
    }
    tracing::info!(event = "protocol.api.listening", address = %listener.local_addr()?, chain_id = identity.chain_id,
        contract_address = %identity.contract_address, database = %database.display(), "Veracity API v1 ready");
    axum::serve(listener, router(service, auth))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    drop(local_node);
    Ok(())
}

fn read_secret(reference: &str) -> Result<String, io::Error> {
    std::env::var(reference)
        .map_err(|_| io::Error::other(format!("missing secret environment variable {reference}")))
}

fn default_database(directory: &Path) -> io::Result<PathBuf> {
    let path = directory.join("protocol.sqlite");
    if !path.try_exists()? && directory.try_exists()? {
        // A previous release may have used a different default filename.
        for entry in std::fs::read_dir(directory)? {
            let existing = entry?.path();
            if existing.extension().is_some_and(|ext| ext == "sqlite") {
                return Err(io::Error::other(
                    "Existing SQLite journal found. Use --database to select the recovery journal for this deployment.",
                ));
            }
        }
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_default_cannot_silently_bypass_a_previous_journal() {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join(".hyperv");
        let default = directory.join("protocol.sqlite");
        assert_eq!(default_database(&directory).unwrap(), default);
        let previous = directory.join("previous.sqlite");
        Store::open(&previous).unwrap();
        assert!(
            default_database(&directory)
                .unwrap_err()
                .to_string()
                .contains("--database")
        );
        assert!(!default.exists());
        Store::open(&default).unwrap();
        assert_eq!(default_database(&directory).unwrap(), default);
    }
}
