use serde_json::{Map, Value};

const MAX_MANIFEST_BYTES: usize = 1_048_576;
const MAX_RULES: usize = 256;
const MAX_CAPABILITIES: usize = 64;
const CAPABILITIES: &[&str] = &[
    "chat.read",
    "chat.write",
    "config.read",
    "config.write",
    "network",
    "project.read",
    "project.write",
    "terminal",
    "ui.dialog",
];

#[derive(Debug, Clone, PartialEq)]
pub struct PluginManifest {
    pub schema_version: u64,
    pub name: String,
    pub version: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub compatibility: Option<String>,
    pub disabled: bool,
    pub capabilities: Vec<String>,
    pub config_schema: Option<Value>,
    pub formatting: Vec<Value>,
    pub commands: Vec<Value>,
    pub extras: Map<String, Value>,
}

impl PluginManifest {
    pub fn parse(input: &str) -> Result<Self, String> {
        if input.len() > MAX_MANIFEST_BYTES {
            return Err(format!(
                "plugin manifest exceeds {MAX_MANIFEST_BYTES} bytes"
            ));
        }

        let value: Value = serde_json::from_str(input).map_err(|error| error.to_string())?;
        let Value::Object(mut fields) = value else {
            return Err("plugin manifest must be a JSON object".to_owned());
        };
        let schema_version = take_u64(&mut fields, "schema_version")?.unwrap_or(0);
        if schema_version > 1 {
            return Err(format!(
                "unsupported plugin manifest version {schema_version}"
            ));
        }

        let name = take_string(&mut fields, "name")?
            .ok_or_else(|| "plugin manifest is missing name".to_owned())?;
        validate_name(&name)?;
        let version = take_string(&mut fields, "version")?;
        if schema_version == 1 && version.is_none() {
            return Err("version 1 plugin manifest is missing version".to_owned());
        }
        if let Some(version) = &version {
            validate_version(version)?;
        }

        let title = take_string(&mut fields, "title")?;
        let description = take_string(&mut fields, "description")?;
        let compatibility = take_string(&mut fields, "a0lite")?;
        let disabled = take_bool(&mut fields, "disabled")?.unwrap_or(false);
        let capabilities = take_strings(&mut fields, "capabilities")?.unwrap_or_default();
        if capabilities.len() > MAX_CAPABILITIES {
            return Err(format!(
                "plugin manifest capabilities exceed {MAX_CAPABILITIES} entries"
            ));
        }
        if schema_version == 1 {
            for capability in &capabilities {
                if !CAPABILITIES.contains(&capability.as_str()) {
                    return Err(format!("unknown plugin capability: {capability}"));
                }
            }
        }

        let config_schema = take_optional_object(&mut fields, "config_schema")?.map(Value::Object);
        let formatting = take_rules(&mut fields, "formatting")?;
        let commands = take_rules(&mut fields, "commands")?;
        let mut extras = take_optional_object(&mut fields, "_extras")?.unwrap_or_default();
        extras.extend(fields);

        Ok(Self {
            schema_version,
            name,
            version,
            title,
            description,
            compatibility,
            disabled,
            capabilities,
            config_schema,
            formatting,
            commands,
            extras,
        })
    }
}

fn take_string(fields: &mut Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match fields.remove(key) {
        Some(Value::String(value)) => Ok(Some(value)),
        Some(_) => Err(format!("plugin manifest field {key} must be a string")),
        None => Ok(None),
    }
}

fn take_u64(fields: &mut Map<String, Value>, key: &str) -> Result<Option<u64>, String> {
    match fields.remove(key) {
        Some(Value::Number(value)) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| format!("plugin manifest field {key} must be a non-negative integer")),
        Some(_) => Err(format!("plugin manifest field {key} must be an integer")),
        None => Ok(None),
    }
}

fn take_bool(fields: &mut Map<String, Value>, key: &str) -> Result<Option<bool>, String> {
    match fields.remove(key) {
        Some(Value::Bool(value)) => Ok(Some(value)),
        Some(_) => Err(format!("plugin manifest field {key} must be a boolean")),
        None => Ok(None),
    }
}

fn take_strings(fields: &mut Map<String, Value>, key: &str) -> Result<Option<Vec<String>>, String> {
    let Some(value) = fields.remove(key) else {
        return Ok(None);
    };
    let Value::Array(values) = value else {
        return Err(format!(
            "plugin manifest field {key} must be an array of strings"
        ));
    };
    values
        .into_iter()
        .map(|value| match value {
            Value::String(value) => Ok(value),
            _ => Err(format!(
                "plugin manifest field {key} must be an array of strings"
            )),
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn take_optional_object(
    fields: &mut Map<String, Value>,
    key: &str,
) -> Result<Option<Map<String, Value>>, String> {
    match fields.remove(key) {
        Some(Value::Object(value)) => Ok(Some(value)),
        Some(_) => Err(format!("plugin manifest field {key} must be an object")),
        None => Ok(None),
    }
}

fn take_rules(fields: &mut Map<String, Value>, key: &str) -> Result<Vec<Value>, String> {
    let Some(value) = fields.remove(key) else {
        return Ok(Vec::new());
    };
    let Value::Array(values) = value else {
        return Err(format!("plugin manifest field {key} must be an array"));
    };
    if values.len() > MAX_RULES {
        return Err(format!(
            "plugin manifest field {key} exceeds {MAX_RULES} entries"
        ));
    }
    Ok(values)
}

fn validate_name(name: &str) -> Result<(), String> {
    let valid_part = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    };
    let mut parts = name.split('/');
    if parts.next().is_some_and(valid_part)
        && parts.next().is_some_and(valid_part)
        && parts.next().is_none()
    {
        Ok(())
    } else {
        Err("plugin name must be lowercase author/repo".to_owned())
    }
}

fn validate_version(version: &str) -> Result<(), String> {
    if !version.is_empty()
        && version.len() <= 64
        && version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+'))
    {
        Ok(())
    } else {
        Err("plugin version must contain only ASCII letters, digits, '.', '-' or '+'".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_existing_python_plugin_manifests_and_preserves_unknown_fields() {
        let manifest = PluginManifest::parse(
            r#"{"name":"a0lite/pipe","title":"Pipe","version":"0.1.0","a0lite":">=0.11.3","legacy_option":{"enabled":true}}"#,
        )
        .expect("legacy manifest should parse");

        assert_eq!(manifest.schema_version, 0);
        assert_eq!(manifest.compatibility.as_deref(), Some(">=0.11.3"));
        assert_eq!(manifest.extras["legacy_option"], json!({"enabled": true}));
    }

    #[test]
    fn bundled_python_plugin_manifests_remain_readable() {
        let manifests = [
            include_str!("../a0lite/plugins/a0lite/acp/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/anthropic/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/codex/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/gemini/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/goal/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/heal/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/image/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/pipe/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/tips/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/transcript/plugin.json"),
            include_str!("../a0lite/plugins/a0lite/update/plugin.json"),
        ];

        for input in manifests {
            PluginManifest::parse(input).expect("bundled plugin manifest should parse");
        }
    }

    #[test]
    fn rejects_unknown_capabilities_in_versioned_manifests() {
        let error = PluginManifest::parse(
            r#"{"schema_version":1,"name":"team/plugin","version":"1.0.0","capabilities":["terminal.root"]}"#,
        )
        .expect_err("unrecognized capabilities must fail closed");

        assert_eq!(error, "unknown plugin capability: terminal.root");
    }

    #[test]
    fn limits_rule_counts_and_manifest_size() {
        let rules = vec![json!({}); MAX_RULES + 1];
        let input = json!({"schema_version": 1, "name": "team/plugin", "version": "1.0.0", "formatting": rules});
        assert_eq!(
            PluginManifest::parse(&input.to_string()).unwrap_err(),
            format!("plugin manifest field formatting exceeds {MAX_RULES} entries")
        );
        let capabilities = vec![json!("chat.read"); MAX_CAPABILITIES + 1];
        let input = json!({"schema_version": 1, "name": "team/plugin", "version": "1.0.0", "capabilities": capabilities});
        assert_eq!(
            PluginManifest::parse(&input.to_string()).unwrap_err(),
            format!("plugin manifest capabilities exceed {MAX_CAPABILITIES} entries")
        );
        assert!(PluginManifest::parse(&" ".repeat(MAX_MANIFEST_BYTES + 1)).is_err());
    }
}
