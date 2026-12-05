//! Frozen JSON scalar reader shared by the TASK-172 freeze and expected-value
//! fixtures. Keeping it in one module means the freeze reader and the test
//! assertions cannot disagree about how a frozen scalar is interpreted.

use serde_json::Value;
use sql_semantic_protocol::LiteralValue;

/// Convert one frozen scalar into its canonical protocol literal.
pub fn literal(value: &Value) -> LiteralValue {
    match value {
        Value::Null => LiteralValue::Null,
        Value::Number(number) => LiteralValue::Number(number.to_string()),
        Value::String(text) => LiteralValue::Text(text.clone()),
        Value::Bool(flag) => LiteralValue::Boolean(*flag),
        other => panic!("unsupported frozen literal: {other}"),
    }
}
