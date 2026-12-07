use proa::config::{Config, Result};

pub async fn config() -> Result<Config> {
    Ok(Config {
        scripts: proa::config::ScriptsConfig {
            dev: "proa dev",
            build: "proa build",
            ..Default::default()
        },
        ..Config::default()
    })
}
