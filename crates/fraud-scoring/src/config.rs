//! Configuration from environment variables (twelve-factor). `.env.example` lists every
//! variable the service reads.

use anyhow::{Context, Result};

/// Settings the service reads at startup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// TCP port for the HTTP server.
    pub port: u16,
}

impl Config {
    pub const DEFAULT_PORT: u16 = 8080;

    /// Reads the process environment.
    pub fn from_env() -> Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Reads settings through `lookup`, so tests never touch the process environment.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let port = match lookup("PORT") {
            None => Self::DEFAULT_PORT,
            Some(raw) => raw
                .trim()
                .parse()
                .with_context(|| format!("PORT must be a number from 0 to 65535, got {raw:?}"))?,
        };
        Ok(Self { port })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |key| pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    #[test]
    fn port_defaults_to_8080() {
        assert_eq!(Config::from_lookup(env(&[])).unwrap().port, 8080);
    }

    #[test]
    fn port_is_read_from_env() {
        assert_eq!(
            Config::from_lookup(env(&[("PORT", "9090")])).unwrap().port,
            9090
        );
    }

    #[test]
    fn bad_port_is_an_error_not_a_default() {
        let err = Config::from_lookup(env(&[("PORT", "eighty")])).unwrap_err();
        assert!(err.to_string().contains("PORT"));
    }
}
