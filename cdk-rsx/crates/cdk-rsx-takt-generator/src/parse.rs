use crate::{Error, failure, pointer};
use serde::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use std::fmt;

pub fn parse(source: &str) -> Result<Value, Error> {
    let mut deserializer = serde_json::Deserializer::from_str(source);
    let value = At(String::new())
        .deserialize(&mut deserializer)
        .map_err(|e| {
            let message = e.to_string();
            if let Some((path, _)) = message.split_once(": duplicate JSON property") {
                failure(path, "duplicate JSON property")
            } else {
                failure("/", message)
            }
        })?;
    deserializer
        .end()
        .map_err(|e| failure("/", e.to_string()))?;
    Ok(value)
}
struct At(String);
impl<'de> DeserializeSeed<'de> for At {
    type Value = Value;
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}
impl<'de> Visitor<'de> for At {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("strict JSON without duplicate object properties")
    }
    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(Value::Number(v.into()))
    }
    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(Value::Number(v.into()))
    }
    fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Value, E> {
        // JSON Schema counts 0.0 and 1e2 as integers. Give validation, code
        // generation and the proof projection the same integer representation.
        if v.fract() == 0.0 && v.abs() < (1_u64 << 53) as f64 {
            return self.visit_i64(v as i64);
        }
        Number::from_f64(v)
            .map(Value::Number)
            .ok_or_else(|| E::custom("non-finite JSON number"))
    }
    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_owned()))
    }
    fn visit_string<E>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) =
            access.next_element_seed(At(format!("{}/{}", self.0, values.len())))?
        {
            values.push(value);
        }
        Ok(Value::Array(values))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        let mut values = Map::new();
        while let Some(key) = access.next_key::<String>()? {
            let path = format!("{}/{}", self.0, pointer(&key));
            if values.contains_key(&key) {
                return Err(serde::de::Error::custom(format!(
                    "{path}: duplicate JSON property"
                )));
            }
            values.insert(key, access.next_value_seed(At(path))?);
        }
        Ok(Value::Object(values))
    }
}
