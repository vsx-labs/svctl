use std::io::IsTerminal;

use clap::Parser;
use svctl_cli::{
    commands::{App, ConfigCommands, TopCommands, UserCommands, WatchtowerCommands},
    config,
    exec::ExecOptions,
    user, watchtower,
};
use svctl_proto::{get_default_config, read_config};

fn main() {
    // let args = vec![
    //     OsString::from("svctl"),
    //     OsString::from("watchtower"),
    //     OsString::from("install"),
    // ];

    // let app = App::parse_from(args);

    let app = App::parse();
    let mut config = get_default_config();

    if false {
        if let Some(config_path) = app.config.as_deref() {
            config = read_config(config_path).expect("invalid config");
        }
    }

    let exec_options = ExecOptions {
        dry_run: true,
        highlight: std::io::stdout().is_terminal(),
        silent: false,
    };

    let _ = match &app.command {
        Some(TopCommands::Config { command }) => match &command {
            Some(ConfigCommands::Show {}) => {
                config::show(&config);
            }
            Some(ConfigCommands::Create { output }) => {
                config::create(output);
            }
            None => {}
        },
        Some(TopCommands::User { command }) => match &command {
            Some(UserCommands::Show {}) => {
                println!("config! {:#?}", config);
                println!("{:?}", config);
            }
            Some(UserCommands::Install {}) => {
                let machine = config
                    .machines
                    .get(0)
                    .expect("at least one machine config is required");

                let _ = user::install(&exec_options, &machine.username);
            }
            None => {}
        },
        Some(TopCommands::Watchtower { command }) => match &command {
            Some(WatchtowerCommands::Install {}) => {
                let machine = config
                    .machines
                    .get(0)
                    .expect("at least one machine config is required");

                let watchtower = machine
                    .watchtower
                    .as_ref()
                    .expect("watchtower configuration not present");
                watchtower::install(&exec_options, machine, &watchtower)
                    .unwrap_or_else(|err| panic!("failed: {:#?}", err));
            }
            None => {}
        },
        None => {}
    };
}
