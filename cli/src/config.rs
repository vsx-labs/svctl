use serde_json;
use std::path::PathBuf;

use svctl_proto::{dev::vsx::svctl::v1::Config, get_default_config};

pub fn show(config: &Config) {
    print!("{:?}", config);
}

pub fn create(output: &Option<PathBuf>) {
    let config = get_default_config();

    if let Some(path) = output {
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("json") => print_json(path, &config),
            Some("yaml") | Some("yml") => print_yaml(path, &config),
            Some("toml") => print_toml(path, &config),
            Some(_ext) => print_json(path, &config),
            None => print_json(path, &config),
        }
    } else {
        print_json(&PathBuf::new(), &config);
    }
}

fn print_json(_path: &PathBuf, config: &Config) {
    let json_string = serde_json::to_string_pretty(config).expect("json serialization failed");
    println!("{}", json_string)
}

fn print_yaml(_path: &PathBuf, config: &Config) {
    let json_string = serde_json::to_string(config).expect("json encode failed");
    let json_value: serde_json::Value =
        serde_json::from_str(&json_string).expect("json decode failed");
    let yaml_string = serde_yaml::to_string(&json_value).expect("yaml encode failed");

    println!("{}", yaml_string)
}

fn print_toml(_path: &PathBuf, config: &Config) {
    let json_string = serde_json::to_string(config).expect("json encode failed");
    let json_value: serde_json::Value =
        serde_json::from_str(&json_string).expect("json decode failed");
    let toml_string = toml::to_string(&json_value).expect("toml encode failed");

    println!("{}", toml_string)
}
