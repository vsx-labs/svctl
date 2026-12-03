use {
    crate::exec::{execute_script, ExecError, ExecOptions},
    askama::Template,
    svctl_proto::dev::vsx::svctl::v1::{Machine, Watchtower},
};

// @see https://github.com/rinja-rs/askama/blob/main/book/src/configuration.md#custom-syntaxes
#[derive(Template)]
#[template(path = "watchtower.install.sh", escape = "none")]

struct InstallTemplate {
    monitor_active_stake: bool,
    validators: Vec<String>,
    telegram: bool,
    telegram_chat_id: String,
    telegram_bot_token: String,
}

pub fn install(
    exec_options: &ExecOptions,
    _machine: &Machine,
    watchtower: &Watchtower,
) -> Result<(), ExecError> {
    let script = render_install_script(watchtower);
    let result = execute_script(exec_options, script);

    result.expect("script execution failed");

    Ok(())
}

fn render_install_script(watchtower: &Watchtower) -> String {
    let mut template = InstallTemplate {
        validators: watchtower.validator_identity.to_vec(),
        monitor_active_stake: watchtower.monitor_active_stake,
        telegram: watchtower.telegram.is_some(),
        telegram_chat_id: "".to_string(),
        telegram_bot_token: "".to_string(),
    };
    match &watchtower.telegram {
        Some(t) => {
            template.telegram_chat_id = t.chat_id.clone();
            template.telegram_bot_token = t.bot_token.clone();
        }
        None => (),
    }
    return template.render().expect("script rendering failed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use svctl_proto::dev::vsx::svctl::v1::{watchtower::Telegram, Watchtower};

    fn assert_render_install_script(watchtower: Watchtower, want: &str) {
        let got = render_install_script(&watchtower);
        assert_eq!(got.trim(), want.trim());
    }

    #[test]
    fn test_render_install_script_empty() {
        let watchtower = Watchtower::default();
        let want = r#"
set -euox

agave-watchtower \
        "#;

        assert_render_install_script(watchtower, want);
    }

    #[test]
    fn test_render_install_script_with_validators() {
        let mut watchtower = Watchtower::default();
        watchtower.monitor_active_stake = true;
        watchtower.validator_identity = vec!["foo".to_string(), "bar".to_string()];
        let want = r#"
set -euox

agave-watchtower \
--monitor-active-stake \
--validator-identity=foo \
--validator-identity=bar \
"#;

        assert_render_install_script(watchtower, want);
    }

    #[test]
    fn test_render_install_script_with_telegram() {
        let mut watchtower = Watchtower::default();
        watchtower.telegram = Some(Telegram {
            bot_token: "foo".to_string(),
            chat_id: "bar".to_string(),
        });
        watchtower.validator_identity = vec!["foo".to_string()];
        let want = r#"
set -euox

agave-watchtower \
--validator-identity=foo \
"#;

        assert_render_install_script(watchtower, want);
    }
}
