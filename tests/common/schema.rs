//! Minimal JSON Schema validator shared by the schema-conformance suites.
//!
//! It supports the keywords the repository's contracts actually use: local and
//! external `$ref`, `oneOf`, `anyOf`, `allOf`, `if`/`then`/`else`, `not`,
//! `const`, `enum`, `type`, numeric and length bounds, `required`,
//! `properties`, `additionalProperties`, `propertyNames`, `dependentRequired`,
//! `items`, `prefixItems`, `minItems`, `maxItems` and `uniqueItems`. Unknown
//! keywords such as `pattern` are ignored, matching the previous validator's
//! behavior; the schema-shape assertions cover the presence of those keywords.

use std::collections::BTreeMap;

use serde_json::Value;

/// A parsed schema root plus the external documents its `$ref`s may name.
pub struct SchemaValidator {
    root: Value,
    documents: BTreeMap<String, Value>,
}

impl SchemaValidator {
    /// Build a validator from a root schema and external documents keyed by the
    /// path suffix used in `$ref` (for example
    /// `schema/protocol-v0.schema.json`).
    pub fn new(root: Value, documents: Vec<(String, Value)>) -> Self {
        Self {
            root,
            documents: documents.into_iter().collect(),
        }
    }

    /// Validate one instance against the root schema.
    pub fn validate(&self, instance: &Value) -> Result<(), String> {
        self.validate_in(&self.root, &self.root, instance, "$")
    }

    fn resolve_ref<'a>(
        &'a self,
        current_root: &'a Value,
        reference: &str,
    ) -> Result<(&'a Value, &'a Value), String> {
        if let Some(pointer) = reference.strip_prefix('#') {
            let schema = current_root
                .pointer(pointer)
                .ok_or_else(|| format!("unresolved local schema reference {reference}"))?;
            return Ok((current_root, schema));
        }

        let (document, pointer) = reference
            .split_once('#')
            .ok_or_else(|| format!("unsupported schema reference {reference}"))?;
        let (_, root) = self
            .documents
            .iter()
            .find(|(suffix, _)| document.ends_with(suffix.as_str()))
            .ok_or_else(|| format!("unresolved external schema reference {reference}"))?;
        let schema = root
            .pointer(pointer)
            .ok_or_else(|| format!("unresolved external schema reference {reference}"))?;
        Ok((root, schema))
    }

    fn validate_in(
        &self,
        root: &Value,
        schema: &Value,
        instance: &Value,
        path: &str,
    ) -> Result<(), String> {
        if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
            let (resolved_root, resolved_schema) = self.resolve_ref(root, reference)?;
            return self.validate_in(resolved_root, resolved_schema, instance, path);
        }

        if let Some(options) = schema.get("oneOf").and_then(Value::as_array) {
            let matches = options
                .iter()
                .filter(|option| self.validate_in(root, option, instance, path).is_ok())
                .count();
            if matches != 1 {
                return Err(format!(
                    "{path}: expected exactly one oneOf branch, matched {matches}"
                ));
            }
        }

        if let Some(options) = schema.get("anyOf").and_then(Value::as_array) {
            if !options
                .iter()
                .any(|option| self.validate_in(root, option, instance, path).is_ok())
            {
                return Err(format!("{path}: did not match any anyOf branch"));
            }
        }

        if let Some(options) = schema.get("allOf").and_then(Value::as_array) {
            for option in options {
                self.validate_in(root, option, instance, path)?;
            }
        }

        if let Some(if_schema) = schema.get("if") {
            if self.validate_in(root, if_schema, instance, path).is_ok() {
                if let Some(then_schema) = schema.get("then") {
                    self.validate_in(root, then_schema, instance, path)?;
                }
            } else if let Some(else_schema) = schema.get("else") {
                self.validate_in(root, else_schema, instance, path)?;
            }
        }

        if let Some(not_schema) = schema.get("not") {
            if self.validate_in(root, not_schema, instance, path).is_ok() {
                return Err(format!("{path}: matched a forbidden not schema"));
            }
        }

        if let Some(expected) = schema.get("const") {
            if instance != expected {
                return Err(format!("{path}: expected const {expected}, got {instance}"));
            }
        }

        if let Some(values) = schema.get("enum").and_then(Value::as_array) {
            if !values.iter().any(|expected| expected == instance) {
                return Err(format!(
                    "{path}: value {instance} is outside enum {values:?}"
                ));
            }
        }

        if let Some(schema_type) = schema.get("type") {
            let valid = match schema_type {
                Value::String(kind) => instance_has_type(instance, kind),
                Value::Array(kinds) => kinds
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|kind| instance_has_type(instance, kind)),
                other => {
                    return Err(format!(
                        "{path}: unsupported schema type declaration {other}"
                    ))
                }
            };
            if !valid {
                return Err(format!("{path}: instance {instance} has unexpected type"));
            }
        }

        if let (Some(minimum), Some(value)) = (
            schema.get("minimum").and_then(Value::as_f64),
            instance.as_f64(),
        ) {
            if value < minimum {
                return Err(format!("{path}: {value} is below minimum {minimum}"));
            }
        }

        if let (Some(maximum), Some(value)) = (
            schema.get("maximum").and_then(Value::as_f64),
            instance.as_f64(),
        ) {
            if value > maximum {
                return Err(format!("{path}: {value} is above maximum {maximum}"));
            }
        }

        if let (Some(min_length), Some(value)) = (
            schema.get("minLength").and_then(Value::as_u64),
            instance.as_str(),
        ) {
            if value.chars().count() < min_length as usize {
                return Err(format!("{path}: string is shorter than {min_length}"));
            }
        }

        if let Some(object) = instance.as_object() {
            if let Some(required) = schema.get("required").and_then(Value::as_array) {
                for key in required.iter().filter_map(Value::as_str) {
                    if !object.contains_key(key) {
                        return Err(format!("{path}: missing required property {key}"));
                    }
                }
            }

            let properties = schema.get("properties").and_then(Value::as_object);
            if let Some(properties) = properties {
                for (key, property_schema) in properties {
                    if let Some(value) = object.get(key) {
                        self.validate_in(root, property_schema, value, &format!("{path}.{key}"))?;
                    }
                }
            }

            match schema.get("additionalProperties") {
                Some(Value::Bool(false)) => {
                    for key in object.keys() {
                        let known =
                            properties.is_some_and(|properties| properties.contains_key(key));
                        if !known {
                            return Err(format!("{path}: unexpected property {key}"));
                        }
                    }
                }
                Some(Value::Object(_)) => {
                    let additional_schema = &schema["additionalProperties"];
                    for (key, value) in object {
                        let known =
                            properties.is_some_and(|properties| properties.contains_key(key));
                        if !known {
                            self.validate_in(
                                root,
                                additional_schema,
                                value,
                                &format!("{path}.{key}"),
                            )?;
                        }
                    }
                }
                _ => {}
            }

            if let Some(name_schema) = schema.get("propertyNames") {
                for key in object.keys() {
                    self.validate_in(
                        root,
                        name_schema,
                        &Value::String(key.clone()),
                        &format!("{path}.<propertyName>"),
                    )?;
                }
            }

            if let Some(dependent) = schema.get("dependentRequired").and_then(Value::as_object) {
                for (key, required) in dependent {
                    if object.contains_key(key) {
                        for dependent_key in required.as_array().into_iter().flatten() {
                            let Some(dependent_key) = dependent_key.as_str() else {
                                continue;
                            };
                            if !object.contains_key(dependent_key) {
                                return Err(format!(
                                    "{path}: property {key} requires {dependent_key}"
                                ));
                            }
                        }
                    }
                }
            }
        }

        if let Some(array) = instance.as_array() {
            let prefix_len = schema
                .get("prefixItems")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            if let Some(prefix_items) = schema.get("prefixItems").and_then(Value::as_array) {
                for (index, item_schema) in prefix_items.iter().enumerate() {
                    if let Some(value) = array.get(index) {
                        self.validate_in(root, item_schema, value, &format!("{path}[{index}]"))?;
                    }
                }
            }
            if let Some(min_items) = schema.get("minItems").and_then(Value::as_u64) {
                if array.len() < min_items as usize {
                    return Err(format!("{path}: array has fewer than {min_items} items"));
                }
            }
            if let Some(max_items) = schema.get("maxItems").and_then(Value::as_u64) {
                if array.len() > max_items as usize {
                    return Err(format!("{path}: array has more than {max_items} items"));
                }
            }
            if schema.get("uniqueItems") == Some(&Value::Bool(true)) {
                for (index, value) in array.iter().enumerate() {
                    if array[..index].contains(value) {
                        return Err(format!("{path}: duplicate array item at index {index}"));
                    }
                }
            }
            if let Some(item_schema) = schema.get("items") {
                for (index, value) in array.iter().enumerate().skip(prefix_len) {
                    self.validate_in(root, item_schema, value, &format!("{path}[{index}]"))?;
                }
            }
        }

        Ok(())
    }
}

fn instance_has_type(instance: &Value, kind: &str) -> bool {
    match kind {
        "object" => instance.is_object(),
        "array" => instance.is_array(),
        "string" => instance.is_string(),
        "integer" => instance
            .as_number()
            .is_some_and(|number| number.is_i64() || number.is_u64()),
        "number" => instance.is_number(),
        "boolean" => instance.is_boolean(),
        "null" => instance.is_null(),
        _ => false,
    }
}
