use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const REGISTER_MAP_JSON: &str = include_str!("../../assets/sigen_register_map.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterDef {
    pub address: u16,
    pub name: String,
    pub identifier: String,
    pub qty: u16,
    pub perm: String,
    pub data_type: String,
    pub gain: f64,
    pub unit: String,
    #[serde(default)]
    pub comment: String,
    pub default_slave: u8,
    pub category: String,
}

#[derive(Debug, Clone)]
pub struct RegisterCatalog {
    pub by_category: HashMap<String, Vec<RegisterDef>>,
    pub by_identifier: HashMap<String, RegisterDef>,
    pub by_slave_address: HashMap<(u8, u16), RegisterDef>,
    pub all: Vec<RegisterDef>,
}

impl RegisterCatalog {
    pub fn load_embedded() -> anyhow::Result<Self> {
        let raw: HashMap<String, Vec<RegisterDef>> = serde_json::from_str(REGISTER_MAP_JSON)?;
        let mut by_category: HashMap<String, Vec<RegisterDef>> = HashMap::new();
        let mut by_identifier: HashMap<String, RegisterDef> = HashMap::new();
        let mut by_slave_address: HashMap<(u8, u16), RegisterDef> = HashMap::new();
        let mut all = Vec::new();

        for (cat, items) in raw {
            let mut normalized = Vec::with_capacity(items.len());
            for mut item in items {
                if item.data_type == "I32" {
                    item.data_type = "S32".to_string();
                }
                by_identifier.insert(item.identifier.clone(), item.clone());
                by_slave_address.insert((item.default_slave, item.address), item.clone());
                all.push(item.clone());
                normalized.push(item);
            }
            by_category.insert(cat, normalized);
        }

        all.sort_by_key(|r| (r.default_slave, r.address));

        Ok(Self {
            by_category,
            by_identifier,
            by_slave_address,
            all,
        })
    }

    pub fn get_by_identifier(&self, identifier: &str) -> Option<&RegisterDef> {
        self.by_identifier.get(identifier)
    }

    pub fn get_by_slave_address(&self, slave_id: u8, address: u16) -> Option<&RegisterDef> {
        self.by_slave_address.get(&(slave_id, address))
    }

    pub fn search(
        &self,
        category: Option<&str>,
        perm: Option<&str>,
        query: Option<&str>,
    ) -> Vec<&RegisterDef> {
        let q = query.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
        let p = perm.map(|s| s.trim().to_ascii_uppercase()).filter(|s| !s.is_empty());
        let c = category.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());

        self.all
            .iter()
            .filter(|r| {
                if let Some(ref cat) = c {
                    if r.category.to_ascii_lowercase() != *cat {
                        return false;
                    }
                }
                if let Some(ref pm) = p {
                    if r.perm.to_ascii_uppercase() != *pm {
                        return false;
                    }
                }
                if let Some(ref needle) = q {
                    let hay = format!(
                        "{} {} {} {}",
                        r.identifier, r.name, r.comment, r.address
                    )
                    .to_ascii_lowercase();
                    if !hay.contains(needle) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_279_registers() {
        let cat = RegisterCatalog::load_embedded().expect("catalog should load");
        assert_eq!(cat.all.len(), 279);
        assert!(cat.by_category.contains_key("plant_running_info"));
        assert!(cat.by_category.contains_key("plant_settings"));
        assert!(cat.by_category.contains_key("inverter_running_info"));
        assert!(cat.by_category.contains_key("inverter_settings"));
        assert!(cat.by_category.contains_key("charger_running_info"));
        assert!(cat.by_category.contains_key("charger_settings"));
        let soc = cat.get_by_slave_address(247, 30014).expect("SOC register");
        assert_eq!(soc.gain, 10.0);
    }
}
