use {
    gen::dev::vsx::svctl::v1::{self, ClusterName::Testnet, Machine, Watchtower},
    prost::Message,
    std::{
        fs::File,
        io::{self, BufRead, BufReader},
        path::Path,
    },
    thiserror::Error,
};

pub mod gen;
pub use gen::dev;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("config invalid")]
    Invalid(#[from] io::Error),
    #[error("unknown configuration error")]
    Unknown,
}

pub fn get_default_config() -> v1::Config {
    // let mut user_config = v1::UserConfig::default();
    // user_config.name = String::from("sol");

    let mut config = v1::Config::default();
    config.dry_run = true;
    config.prompt = true;
    config.debug = true;

    config.machines = vec![
        Machine {
            cluster: Testnet as i32,
            name: "primary".to_string(),
            ip_address: "0.0.0.0".to_string(),
            username: "sol".to_string(),
            home_path: "/home/{username}".to_string(),
            source_path: "{home_path}/src".to_string(),
            ledger_path: "/mnt/ledger/{cluster}".to_string(),
            accounts_path: "/mnt/accounts/{cluster}".to_string(),
            snapshot_path: "/mnt/snapshots/{cluster}".to_string(),
            validator_junk_pubkey: "".to_string(),
            validator_identity_pubkey: "".to_string(),
            vote_account_identity_pubkey: "".to_string(),
            validator_withdrawer_pubkey: "".to_string(),
            vote_account_withdrawer_pubkey: "".to_string(),
            watchtower: Some(Watchtower {
                monitor_active_stake: true,
                validator_identity: vec![],
                minimum_validator_identity_balance: 10,
                interval: 1,
                telegram: None,
                twilio: None,
                pagerduty: None,
                slack: None,
                discord: None,
            }),
        },
        Machine {
            cluster: Testnet as i32,
            name: "backup".to_string(),
            ip_address: "0.0.0.0".to_string(),
            username: "sol".to_string(),
            home_path: "/home/{username}".to_string(),
            source_path: "{home_path}/src".to_string(),
            ledger_path: "/mnt/ledger/{cluster}".to_string(),
            accounts_path: "/mnt/accounts/{cluster}".to_string(),
            snapshot_path: "/mnt/snapshots/{cluster}".to_string(),
            validator_junk_pubkey: "".to_string(),
            validator_identity_pubkey: "".to_string(),
            vote_account_identity_pubkey: "".to_string(),
            validator_withdrawer_pubkey: "".to_string(),
            vote_account_withdrawer_pubkey: "".to_string(),
            watchtower: Some(Watchtower {
                monitor_active_stake: true,
                validator_identity: vec![],
                minimum_validator_identity_balance: 10,
                interval: 1,
                telegram: None,
                twilio: None,
                pagerduty: None,
                slack: None,
                discord: None,
            }),
        },
    ];

    // config.user = Some(user_config);

    // config.user_name = String::from("sol");
    // config.home_path = String::from(format!("/home/{0}", config.user_name));
    // config.source_path = String::from("src/github.com");
    // config.clusters = vec![];
    // config.machines = vec![];

    config
}

pub fn read_config(path: &Path) -> Result<v1::Config, ConfigError> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    // let capacity = reader.capacity();
    let buffer = reader.fill_buf()?;
    let mut config = get_default_config();
    let result = v1::Config::merge_length_delimited(&mut config, buffer);
    result.unwrap_or_else(|err| {
        panic!("invalid config: {err}");
    });
    return Ok(config);
}
