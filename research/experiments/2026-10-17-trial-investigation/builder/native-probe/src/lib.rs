pub mod root {
    pub fn candid() -> Result<String, String> {
        Ok(if cfg!(feature = "revision-two") {
            "service : { value : () -> (nat64) query; set_summary : (text) -> () }"
        } else {
            "service : { value : () -> (nat64) query }"
        }
        .to_string())
    }
}
