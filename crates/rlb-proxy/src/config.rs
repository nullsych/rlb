use core::str;
use serde::Deserialize;
use std::{collections::HashSet, net::SocketAddr, path::Path};
use std::{fmt, fs, io};

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BalanceAlgorithm {
    RoundRobin,
    LeastConnections,
    PowerofTwoChoices,
    // PeakEWMA, // TODO for L7, when we would have req delay (req<->resp)
    //
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendConfig {
    pub addr: SocketAddr,
    pub weight: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub listen: SocketAddr,
    pub algorithm: BalanceAlgorithm,

    #[serde(default = "Config::default_tcp_nodelay")]
    pub tcp_nodelay: bool,

    #[serde(rename = "backend")]
    pub backends: Vec<BackendConfig>,
}

#[derive(Debug)]
pub enum ConfigErr {
    Read(io::Error),
    Parse(toml::de::Error),
    Invalid(String),
}

impl fmt::Display for ConfigErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigErr::Read(e) => write!(f, "cannot read backend's config file: {e}"),
            ConfigErr::Parse(e) => write!(f, "cannot parse backend's config file:\n{e}"),
            ConfigErr::Invalid(e) => write!(f, "invalid backend's config file: {e}"),
        }
    }
}

impl std::error::Error for ConfigErr {
    // to have a Result propagation
}

impl Config {
    pub fn load(path: &Path) -> Result<Config, ConfigErr> {
        let content = fs::read_to_string(path).map_err(ConfigErr::Read)?;
        Config::parse(&content)
    }

    pub fn parse(content: &str) -> Result<Config, ConfigErr> {
        let config: Config = toml::from_str(content).map_err(ConfigErr::Parse)?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), ConfigErr> {
        if self.backends.is_empty() {
            return Err(ConfigErr::Invalid(
                "no backend found! Add at least one in .toml config file.".into(),
            ));
        }

        let mut twice = HashSet::new();

        for b in &self.backends {
            if b.weight == 0 {
                return Err(ConfigErr::Invalid(format!(
                    "backend {} has zero weight",
                    b.addr
                )));
            }

            if !twice.insert(b.addr) {
                return Err(ConfigErr::Invalid(format!(
                    "backend {} was listed twice!",
                    b.addr
                )));
            }
        }

        Ok(())
    }

    // if no field in .toml -> return true as default
    pub fn default_tcp_nodelay() -> bool {
        println!(
            "'tcp_nodelay' field was not found in .toml, so disabling Nagle's Algo by default"
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*; // all in here

    const CONFIG: &str = r#"
        listen = "0.0.0.0:8080"
        algorithm = "round_robin"

        [[backend]]
        addr = "127.0.0.1:9001"
        weight = 1

        [[backend]]
        addr = "127.0.0.1:9002"
        weight = 3
    "#;

    #[test]
    fn parse_config() {
        let c = Config::parse(CONFIG).unwrap();
        assert_eq!(c.listen.port(), 8080);
        assert_eq!(c.algorithm, BalanceAlgorithm::RoundRobin);
        assert_eq!(c.backends.len(), 2);
        assert_eq!(c.backends[1].weight, 3);
    }

    #[test]
    fn asser_unknown_algorithm() {
        let t = CONFIG.replace("round_robin", "roundrobin");
        assert!(matches!(Config::parse(&t), Err(ConfigErr::Parse(_))));
    }

    #[test]
    fn assert_bad_address() {
        let t = CONFIG.replace("127.0.0.1:9001", "bad_address");
        assert!(matches!(Config::parse(&t), Err(ConfigErr::Parse(_))));
    }

    #[test]
    fn assert_no_backends() {
        let t = r#"listen = "0.0.0.0:8080"
                   algorithm = "round_robin"
                   backend = []"#;
        assert!(matches!(Config::parse(t), Err(ConfigErr::Invalid(_))));
    }

    #[test]
    fn assert_zero_weight() {
        let t = CONFIG.replace("weight = 3", "weight = 0");
        assert!(matches!(Config::parse(&t), Err(ConfigErr::Invalid(_))));
    }

    #[test]
    fn assert_duplicate_backend() {
        let t = CONFIG.replace("9002", "9001");
        assert!(matches!(Config::parse(&t), Err(ConfigErr::Invalid(_))));
    }
}
