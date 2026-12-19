use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub management: Management,
    pub app_pools: Vec<AppPool>,
    pub sites: Vec<Site>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Management {
    pub listen: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPool {
    pub name: String,
    pub enabled: bool,
    pub max_processes: u32,
    pub auto_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub name: String,
    pub enabled: bool,
    pub app_pool: String,
    pub physical_path: PathBuf,
    pub bindings: Vec<Binding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Binding {
    pub protocol: String,
    pub host: String,
    pub port: u16,
    pub certificate: Option<String>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read configuration {}", path.display()))?;
        let config: Self = serde_json::from_str(&text)
            .with_context(|| format!("failed to parse configuration {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        let pools: HashSet<_> = self
            .app_pools
            .iter()
            .map(|pool| pool.name.as_str())
            .collect();
        for pool in &self.app_pools {
            if pool.name.trim().is_empty() {
                bail!("application pool names cannot be empty");
            }
            if pool.max_processes == 0 {
                bail!("application pool {} has max_processes=0", pool.name);
            }
        }
        for site in &self.sites {
            if site.name.trim().is_empty() {
                bail!("site names cannot be empty");
            }
            if !pools.contains(site.app_pool.as_str()) {
                bail!(
                    "site {} references unknown app pool {}",
                    site.name,
                    site.app_pool
                );
            }
            if site.enabled && !site.physical_path.is_dir() {
                bail!(
                    "site {} physical path does not exist: {}",
                    site.name,
                    site.physical_path.display()
                );
            }
            for binding in &site.bindings {
                if binding.protocol != "http" && binding.protocol != "https" {
                    bail!(
                        "site {} has unsupported protocol {}",
                        site.name,
                        binding.protocol
                    );
                }
                if binding.protocol == "https" && binding.certificate.is_none() {
                    bail!(
                        "HTTPS binding for site {} requires a certificate",
                        site.name
                    );
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config {
            management: Management {
                listen: "127.0.0.1:8181".into(),
            },
            app_pools: vec![AppPool {
                name: "Default".into(),
                enabled: true,
                max_processes: 1,
                auto_start: true,
            }],
            sites: vec![Site {
                name: "Test".into(),
                enabled: true,
                app_pool: "Default".into(),
                physical_path: ".".into(),
                bindings: vec![Binding {
                    protocol: "http".into(),
                    host: "".into(),
                    port: 8080,
                    certificate: None,
                }],
            }],
        }
    }

    #[test]
    fn rejects_unknown_app_pool() {
        let mut c = config();
        c.sites[0].app_pool = "Missing".into();
        assert!(c.validate().is_err());
    }

    #[test]
    fn rejects_https_without_certificate() {
        let mut c = config();
        c.sites[0].bindings[0].protocol = "https".into();
        assert!(c.validate().is_err());
    }
}
