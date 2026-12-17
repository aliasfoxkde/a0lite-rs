use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub fn merge(target: &mut Map<String, Value>, source: &Map<String, Value>) {
    for (key, value) in source {
        match (target.get_mut(key), value.as_object()) {
            (Some(Value::Object(existing)), Some(incoming)) => merge(existing, incoming),
            _ => {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}

pub fn parse_env(text: &str, source: &str) -> Result<BTreeMap<String, String>, String> {
    if text.contains('\0') {
        return Err(format!("Invalid environment in {source}"));
    }
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() || name.starts_with('#') {
            continue;
        }
        values.insert(
            name.to_owned(),
            value.trim().trim_matches(['"', '\'']).to_owned(),
        );
    }
    Ok(values)
}

pub fn resolve(value: &str, environment: &BTreeMap<String, String>) -> String {
    value
        .strip_prefix('$')
        .map(|name| environment.get(name).cloned().unwrap_or_default())
        .unwrap_or_else(|| value.to_owned())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub settings: Map<String, Value>,
    pub environment: BTreeMap<String, String>,
}

pub fn load(roots_closest_first: &[impl AsRef<Path>]) -> Result<Snapshot, String> {
    let mut snapshot = Snapshot {
        settings: Map::new(),
        environment: BTreeMap::new(),
    };
    for root in roots_closest_first.iter().rev() {
        let root = root.as_ref();
        let config = root.join("config.json");
        if config.is_file() {
            let text = fs::read_to_string(&config)
                .map_err(|error| format!("{}: {error}", config.display()))?;
            let value: Value = serde_json::from_str(&text)
                .map_err(|error| format!("{}: {error}", config.display()))?;
            let Some(values) = value.as_object() else {
                return Err(format!("Expected a JSON object in {}", config.display()));
            };
            merge(&mut snapshot.settings, values);
        }
        let env = root.join(".env");
        if env.is_file() {
            let text =
                fs::read_to_string(&env).map_err(|error| format!("{}: {error}", env.display()))?;
            snapshot
                .environment
                .extend(parse_env(&text, &env.display().to_string())?);
        }
    }
    Ok(snapshot)
}

pub fn apply_launch_overrides(snapshot: &mut Snapshot, overrides: Option<&Map<String, Value>>) {
    if let Some(overrides) = overrides {
        merge(&mut snapshot.settings, overrides);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nested_objects_merge_and_other_values_replace() {
        let mut base = json!({"model":"a", "params":{"temperature":0.2,"top_p":0.8}})
            .as_object()
            .unwrap()
            .clone();
        let update = json!({"model":"b", "params":{"temperature":0.4}});
        merge(&mut base, update.as_object().unwrap());
        assert_eq!(
            Value::Object(base),
            json!({"model":"b", "params":{"temperature":0.4,"top_p":0.8}})
        );
    }

    #[test]
    fn dotenv_values_and_resolution_follow_reference_rules() {
        let values = parse_env(
            "# ignored\nexport KEY=\"secret value\"\nEMPTY=\ninvalid\n",
            ".env",
        )
        .unwrap();
        assert_eq!(values["KEY"], "secret value");
        assert_eq!(values["EMPTY"], "");
        assert_eq!(resolve("$KEY", &values), "secret value");
        assert_eq!(resolve("literal", &values), "literal");
        assert!(parse_env("BAD=\0VALUE", ".env").is_err());
    }

    #[test]
    fn launch_overrides_merge_into_the_process_snapshot_only() {
        let mut snapshot = Snapshot {
            settings: json!({"model":"local", "params":{"temperature":0.2}})
                .as_object()
                .unwrap()
                .clone(),
            environment: BTreeMap::from([("TOKEN".to_owned(), "secret".to_owned())]),
        };
        let overrides = json!({"params":{"top_p":0.8}});
        apply_launch_overrides(&mut snapshot, overrides.as_object());

        assert_eq!(
            Value::Object(snapshot.settings),
            json!({"model":"local", "params":{"temperature":0.2,"top_p":0.8}})
        );
        assert_eq!(snapshot.environment["TOKEN"], "secret");
    }
}
