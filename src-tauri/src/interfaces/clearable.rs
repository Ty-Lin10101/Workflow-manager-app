use std::fmt;
use std::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, Error as DeError, Visitor};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Clearable<T> {
    Absent,
    Clear,
    Set(T),
}

impl<T> From<Clearable<T>> for Option<Option<T>> {
    fn from(value: Clearable<T>) -> Self {
        match value {
            Clearable::Absent => None,
            Clearable::Clear => Some(None),
            Clearable::Set(value) => Some(Some(value)),
        }
    }
}

const MISSING_KEY_ERROR_MARKER: &str = "missing required key";

impl<'de, T> Deserialize<'de> for Clearable<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match deserializer.deserialize_any(ClearableVisitor(PhantomData)) {
            Ok(value) => Ok(value),
            Err(error) => {
                if error.to_string().contains(MISSING_KEY_ERROR_MARKER) {
                    Ok(Clearable::Absent)
                } else {
                    Err(error)
                }
            }
        }
    }
}

struct ClearableVisitor<T>(PhantomData<T>);

impl<'de, T> Visitor<'de> for ClearableVisitor<T>
where
    T: Deserialize<'de>,
{
    type Value = Clearable<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a value, null, or an absent command argument")
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        Ok(Clearable::Absent)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        Ok(Clearable::Clear)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        self.set(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        self.set(Value::from(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        self.set(Value::from(value))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        self.set(Value::from(value))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        self.set(Value::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
    where
        E: DeError,
    {
        self.set(Value::String(value))
    }
}

impl<'de, T> ClearableVisitor<T>
where
    T: Deserialize<'de>,
{
    fn set<E>(self, value: Value) -> Result<Clearable<T>, E>
    where
        E: DeError,
    {
        T::deserialize(value)
            .map(Clearable::Set)
            .map_err(|error| E::custom(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::{Error, Visitor};
    use serde_json::json;

    struct TauriLikeCommandArg {
        args: Value,
        key: &'static str,
    }

    impl<'de> Deserializer<'de> for TauriLikeCommandArg {
        type Error = serde_json::Error;

        fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: Visitor<'de>,
        {
            match self.args.get(self.key) {
                Some(value) => value.clone().deserialize_any(visitor),
                None => Err(Self::Error::custom(format!(
                    "command test missing required key {}",
                    self.key
                ))),
            }
        }

        fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
        where
            V: Visitor<'de>,
        {
            match self.args.get(self.key) {
                Some(value) => value.clone().deserialize_option(visitor),
                None => visitor.visit_none(),
            }
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes
            byte_buf unit unit_struct newtype_struct seq tuple tuple_struct map
            struct enum identifier ignored_any
        }
    }

    fn decode(args: Value, key: &'static str) -> Result<Clearable<i64>, serde_json::Error> {
        Clearable::<i64>::deserialize(TauriLikeCommandArg { args, key })
    }

    #[test]
    fn null_argument_decodes_as_clear() {
        let decoded = decode(json!({ "dueAt": null }), "dueAt").unwrap();
        assert_eq!(decoded, Clearable::Clear);
    }

    #[test]
    fn present_argument_decodes_as_set() {
        let decoded = decode(json!({ "dueAt": 42 }), "dueAt").unwrap();
        assert_eq!(decoded, Clearable::Set(42));
    }

    #[test]
    fn missing_argument_decodes_as_absent() {
        let decoded = decode(json!({ "id": 3 }), "dueAt").unwrap();
        assert_eq!(decoded, Clearable::Absent);
    }

    #[test]
    fn wrong_type_argument_is_rejected() {
        assert!(decode(json!({ "dueAt": "soon" }), "dueAt").is_err());
        assert!(decode(json!({ "dueAt": true }), "dueAt").is_err());
    }

    #[test]
    fn string_argument_supports_set_and_clear() {
        let set = Clearable::<String>::deserialize(TauriLikeCommandArg {
            args: json!({ "color": "#00aa88" }),
            key: "color",
        })
        .unwrap();
        assert_eq!(set, Clearable::Set("#00aa88".to_string()));
        let clear = Clearable::<String>::deserialize(TauriLikeCommandArg {
            args: json!({ "color": null }),
            key: "color",
        })
        .unwrap();
        assert_eq!(clear, Clearable::Clear);
    }

    #[test]
    fn plain_json_null_decodes_as_clear() {
        let decoded: Clearable<i64> = serde_json::from_value(json!(null)).unwrap();
        assert_eq!(decoded, Clearable::Clear);
        let decoded: Clearable<i64> = serde_json::from_value(json!(7)).unwrap();
        assert_eq!(decoded, Clearable::Set(7));
    }

    #[test]
    fn converts_to_double_option() {
        assert_eq!(Option::<Option<i64>>::from(Clearable::Absent), None);
        assert_eq!(Option::<Option<i64>>::from(Clearable::Clear), Some(None));
        assert_eq!(
            Option::<Option<i64>>::from(Clearable::Set(7)),
            Some(Some(7))
        );
    }
}
