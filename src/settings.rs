use config::Config;
use eyre::WrapErr;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub port: u16,
    pub base_url: String,
}

impl Settings {
    pub fn new() -> eyre::Result<Self> {
        let config = Config::builder()
            .add_source(config::File::with_name("Settings"))
            .build()
            .wrap_err("failed to load config file")?;

        config
            .try_deserialize()
            .wrap_err("failed to deserialize settings")
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            port: 8080,
            base_url: "http://localhost:8080".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings() {
        let settings = Settings::new().unwrap();
        assert_eq!(settings.port, 6969);
    }
}
