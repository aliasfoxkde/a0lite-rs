use serde_json::{Map, Value, json};

#[derive(Debug, PartialEq, Eq)]
pub struct PreparedSelection {
    pub output: String,
    pub updates: Option<Map<String, Value>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SelectionError {
    InvalidArguments(&'static str),
    EmptySelection,
    ProviderNotSelected,
    UnknownProvider(String),
    ProviderConfiguration(String),
}

pub fn prepare(
    settings: &Map<String, Value>,
    args: &[String],
) -> Result<Option<PreparedSelection>, SelectionError> {
    let Some(command) = args.first().map(String::as_str) else {
        return Ok(None);
    };
    if !matches!(command, "provider" | "model") {
        return Ok(None);
    }
    if args.len() > 2 {
        return Err(SelectionError::InvalidArguments(if command == "provider" {
            "usage: caffeine provider [name]"
        } else {
            "usage: caffeine model [id]"
        }));
    }
    if args.len() == 1 {
        let selected = settings
            .get(command)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty());
        return Ok(Some(PreparedSelection {
            output: selected
                .unwrap_or(if command == "provider" {
                    "No provider is set"
                } else {
                    "No model is set"
                })
                .to_owned(),
            updates: None,
        }));
    }

    let selection = &args[1];
    if selection.is_empty() {
        return Err(SelectionError::EmptySelection);
    }
    let mut updates = Map::new();
    if command == "model" {
        let Some(provider_name) = settings.get("provider").and_then(Value::as_str) else {
            return Err(SelectionError::ProviderNotSelected);
        };
        let Some(provider_settings) = settings
            .get("providers")
            .and_then(|providers| providers.get(provider_name))
        else {
            return Err(SelectionError::UnknownProvider(provider_name.to_owned()));
        };
        validate_native_provider(provider_name, provider_settings)?;
        updates.insert("model".to_owned(), json!(selection));
    } else {
        let Some(provider_settings) = settings
            .get("providers")
            .and_then(Value::as_object)
            .and_then(|providers| providers.get(selection))
        else {
            return Err(SelectionError::UnknownProvider(selection.clone()));
        };
        validate_native_provider(selection, provider_settings)?;
        let key = provider_settings
            .get("key")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| format!("${}_API_KEY", normalize_name(selection)));
        let mut selected_provider = Map::new();
        selected_provider.insert("key".to_owned(), json!(key));
        let mut providers = Map::new();
        providers.insert(selection.clone(), Value::Object(selected_provider));
        updates.insert("provider".to_owned(), json!(selection));
        updates.insert("providers".to_owned(), Value::Object(providers));
        if settings.get("provider").and_then(Value::as_str) != Some(selection) {
            updates.insert("model".to_owned(), json!(""));
        }
    }
    Ok(Some(PreparedSelection {
        output: selection.clone(),
        updates: Some(updates),
    }))
}

fn validate_native_provider(name: &str, settings: &Value) -> Result<(), SelectionError> {
    let provider = crate::provider::Provider::from_settings(name, settings)
        .map_err(|error| SelectionError::ProviderConfiguration(error.to_string()))?;
    if provider.api != "chat" {
        return Err(SelectionError::ProviderConfiguration(format!(
            "provider {name} uses unsupported provider API: {}",
            provider.api
        )));
    }
    Ok(())
}

fn normalize_name(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings() -> Map<String, Value> {
        json!({
            "provider":"first",
            "model":"old-model",
            "providers":{
                "first":{"url":"http://127.0.0.1:1/v1","key":"$FIRST_KEY"},
                "second":{"url":"http://127.0.0.1:2/v1"}
            }
        })
        .as_object()
        .unwrap()
        .clone()
    }

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn shows_current_provider_and_model_without_writing() {
        let settings = settings();
        let provider = prepare(&settings, &args(&["provider"])).unwrap().unwrap();
        let model = prepare(&settings, &args(&["model"])).unwrap().unwrap();
        assert_eq!(provider.output, "first");
        assert_eq!(model.output, "old-model");
        assert!(provider.updates.is_none());
        assert!(model.updates.is_none());
    }

    #[test]
    fn provider_change_preserves_key_and_clears_previous_model() {
        let settings = settings();
        let prepared = prepare(&settings, &args(&["provider", "second"]))
            .unwrap()
            .unwrap();
        let updates = prepared.updates.unwrap();
        assert_eq!(updates["provider"], "second");
        assert_eq!(updates["model"], "");
        assert_eq!(updates["providers"]["second"]["key"], "$SECOND_API_KEY");
    }

    #[test]
    fn model_accepts_typed_ids_and_requires_a_supported_provider() {
        let settings = settings();
        let prepared = prepare(&settings, &args(&["model", "not-listed"]))
            .unwrap()
            .unwrap();
        assert_eq!(prepared.output, "not-listed");
        assert_eq!(prepared.updates.unwrap()["model"], "not-listed");

        let no_provider = Map::new();
        assert_eq!(
            prepare(&no_provider, &args(&["model", "id"])),
            Err(SelectionError::ProviderNotSelected)
        );
        let unsupported = json!({
            "provider":"gemini",
            "providers":{"gemini":{"url":"http://localhost","api":"gemini"}}
        });
        assert!(matches!(
            prepare(unsupported.as_object().unwrap(), &args(&["model", "id"])),
            Err(SelectionError::ProviderConfiguration(_))
        ));
    }
}
