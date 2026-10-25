#[cfg(test)]
mod tests {
    use candid::{CandidType, Deserialize};
    use candid::ser::IDLBuilder;
    #[cfg(feature = "cache-api")]
    use candid::ser::{clear_header_cache, header_cache_stats};
    #[cfg(not(feature = "cache-api"))]
    fn clear_header_cache() {}
    use candid::utils::{ArgumentEncoder, encode_args_ref};
    use serde::ser::Error as _;

    #[derive(Clone, Debug, PartialEq, CandidType, Deserialize)]
    struct Node {
        value: u64,
        next: Option<Box<Node>>,
    }

    #[derive(Clone, CandidType)]
    struct Borrowed<'a> {
        text: &'a str,
        bytes: &'a [u8],
    }

    fn fresh<T: ArgumentEncoder>(value: T) -> Vec<u8> {
        let mut builder = IDLBuilder::new();
        value.encode(&mut builder).unwrap();
        builder.serialize_to_vec().unwrap()
    }

    #[test]
    fn cached_recursive_borrowed_arguments_match_fresh_order_and_values() {
        clear_header_cache();
        for value in [1, 2, 99] {
            let text = format!("payload-{value}");
            let bytes = [value as u8, 2, 3];
            let node = Node { value, next: Some(Box::new(Node { value: value + 1, next: None })) };
            let args = (node, Borrowed { text: &text, bytes: &bytes }, value as i64);
            let expected = fresh(args.clone());
            assert_eq!(candid::encode_args(args.clone()).unwrap(), expected);
            assert_eq!(encode_args_ref(&args).unwrap(), expected);
            #[cfg(feature = "cache-api")]
            assert_eq!(header_cache_stats().entries, 1);
        }
        #[cfg(feature = "cache-api")]
        assert!(header_cache_stats().header_bytes > 10);
    }

    struct Varying(Vec<u64>);
    impl ArgumentEncoder for Varying {
        fn encode(self, builder: &mut IDLBuilder) -> candid::Result<()> {
            self.encode_ref(builder)
        }
        fn encode_ref(&self, builder: &mut IDLBuilder) -> candid::Result<()> {
            for item in &self.0 { builder.arg(item)?; }
            Ok(())
        }
    }

    #[test]
    fn custom_argument_count_is_never_cached() {
        clear_header_cache();
        for values in [vec![], vec![1], vec![2, 3], vec![4]] {
            let expected = fresh(Varying(values.clone()));
            assert_eq!(candid::encode_args(Varying(values)).unwrap(), expected);
            #[cfg(feature = "cache-api")]
            assert_eq!(header_cache_stats().entries, 0);
        }
    }

    struct Fails(bool);
    impl CandidType for Fails {
        fn _ty() -> candid::types::Type { u64::ty() }
        fn idl_serialize<S: candid::types::Serializer>(&self, serializer: S) -> Result<(), S::Error> {
            if self.0 { Err(S::Error::custom("intentional value failure")) }
            else { serializer.serialize_nat64(42) }
        }
    }
    struct FailWrite;
    impl std::io::Write for FailWrite {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("intentional output failure"))
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }

    #[test]
    fn failures_do_not_publish_or_poison_a_header() {
        clear_header_cache();
        assert!(candid::encode_one(Fails(true)).is_err());
        #[cfg(feature = "cache-api")]
        assert_eq!(header_cache_stats().entries, 0);
        assert!(candid::write_args(&mut FailWrite, (17u128,)).is_err());
        #[cfg(feature = "cache-api")]
        assert_eq!(header_cache_stats().entries, 0);
        assert_eq!(candid::encode_one(Fails(false)).unwrap(), fresh((Fails(false),)));
        #[cfg(feature = "cache-api")]
        let stats = header_cache_stats();
        #[cfg(feature = "cache-api")]
        assert_eq!(stats.entries, 1);
        assert!(candid::encode_one(Fails(true)).is_err());
        #[cfg(feature = "cache-api")]
        assert_eq!(header_cache_stats(), stats);
    }

    struct Reenter(u64);
    impl CandidType for Reenter {
        fn _ty() -> candid::types::Type { u64::ty() }
        fn idl_serialize<S: candid::types::Serializer>(&self, serializer: S) -> Result<(), S::Error> {
            let _ = candid::encode_one(self.0).map_err(S::Error::custom)?;
            serializer.serialize_nat64(self.0)
        }
    }

    #[derive(Default)]
    struct ReentrantWriter {
        bytes: Vec<u8>,
        called: bool,
    }
    impl std::io::Write for ReentrantWriter {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if !self.called {
                self.called = true;
                candid::encode_one(77u64).unwrap();
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }

    #[test]
    fn callbacks_can_reenter_on_misses_and_hits() {
        clear_header_cache();
        for value in [1, 2, 3] {
            assert_eq!(candid::encode_one(Reenter(value)).unwrap(), fresh((value,)));
        }
        #[cfg(feature = "cache-api")]
        assert_eq!(header_cache_stats().entries, 2);
        clear_header_cache();
        for value in [1u64, 2, 3] {
            let mut writer = ReentrantWriter::default();
            candid::write_args(&mut writer, (value,)).unwrap();
            assert_eq!(writer.bytes, fresh((value,)));
            #[cfg(feature = "cache-api")]
            assert_eq!(header_cache_stats().entries, 1);
        }
    }

    struct InvalidSchema;
    impl CandidType for InvalidSchema {
        fn _ty() -> candid::types::Type {
            candid::types::TypeInner::Var("missing_type_definition".into()).into()
        }
        fn idl_serialize<S: candid::types::Serializer>(&self, serializer: S) -> Result<(), S::Error> {
            serializer.serialize_null(())
        }
    }

    #[test]
    fn invalid_schema_does_not_publish_a_header() {
        clear_header_cache();
        assert!(candid::encode_one(InvalidSchema).is_err());
        #[cfg(feature = "cache-api")]
        assert_eq!(header_cache_stats().entries, 0);
    }

    #[test]
    fn cache_statistics_count_headers_and_keep_values_out() {
        clear_header_cache();
        for value in [1u64, 42, u64::MAX] {
            let bytes = candid::encode_one(value).unwrap();
            assert_eq!(candid::decode_one::<u64>(&bytes).unwrap(), value);
            #[cfg(feature = "cache-api")]
            assert_eq!(header_cache_stats().entries, 1);
            #[cfg(feature = "cache-api")]
            assert_eq!(header_cache_stats().header_bytes, 7);
        }
        assert_eq!(candid::encode_args(()).unwrap(), b"DIDL\0\0");
        #[cfg(feature = "cache-api")]
        assert_eq!(header_cache_stats().entries, 2);
        #[cfg(feature = "cache-api")]
        assert_eq!(header_cache_stats().header_bytes, 13);
    }

    thread_local! { static TEXT_SCHEMA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    struct ChangingSchema;
    impl CandidType for ChangingSchema {
        fn _ty() -> candid::types::Type {
            if TEXT_SCHEMA.get() { String::ty() } else { u64::ty() }
        }
        fn idl_serialize<S: candid::types::Serializer>(&self, serializer: S) -> Result<(), S::Error> {
            if TEXT_SCHEMA.get() { serializer.serialize_text("dynamic") }
            else { serializer.serialize_nat64(123) }
        }
    }
    impl ArgumentEncoder for ChangingSchema {
        fn encode(self, builder: &mut IDLBuilder) -> candid::Result<()> { self.encode_ref(builder) }
        fn encode_ref(&self, builder: &mut IDLBuilder) -> candid::Result<()> {
            builder.arg(self)?;
            Ok(())
        }
    }

    #[test]
    fn explicitly_uncached_encoders_keep_runtime_dependent_schemas() {
        clear_header_cache();
        for text in [false, true, false] {
            TEXT_SCHEMA.set(text);
            let bytes = candid::encode_args(ChangingSchema).unwrap();
            assert_eq!(bytes, fresh(ChangingSchema));
            if text { assert_eq!(candid::decode_one::<String>(&bytes).unwrap(), "dynamic"); }
            else { assert_eq!(candid::decode_one::<u64>(&bytes).unwrap(), 123); }
            #[cfg(feature = "cache-api")]
            assert_eq!(header_cache_stats().entries, 0);
        }
    }

    #[test]
    fn dynamic_value_args_do_not_enter_the_typed_header_cache() {
        use candid::types::value::IDLValue;
        clear_header_cache();
        for value in [IDLValue::Nat64(1), IDLValue::Text("dynamic".into()), IDLValue::Bool(true)] {
            let mut builder = IDLBuilder::new();
            builder.value_arg(&value).unwrap();
            let bytes = builder.serialize_to_vec().unwrap();
            let decoded = candid::types::value::IDLArgs::from_bytes(&bytes).unwrap();
            assert_eq!(decoded.args, [value]);
            #[cfg(feature = "cache-api")]
            assert_eq!(header_cache_stats().entries, 0);
        }
    }
}
