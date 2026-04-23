use crate::core::registry::Operation;
use anyhow::Result;
use base64::prelude::*;

pub struct Base64Encode;

impl Operation for Base64Encode {
    fn name(&self) -> &'static str {
        "base64_encode"
    }

    fn description(&self) -> &'static str {
        "Encode input data to Base64 format."
    }

    fn execute(&self, input: &[u8]) -> Result<Vec<u8>> {
        let b64_string = BASE64_STANDARD.encode(input);
        Ok(b64_string.into_bytes())
    }
}

pub struct Base64Decode;

impl Operation for Base64Decode {
    fn name(&self) -> &'static str {
        "base64_decode"
    }

    fn description(&self) -> &'static str {
        "Decode Base64 encoded data."
    }

    fn execute(&self, input: &[u8]) -> Result<Vec<u8>> {
        let decoded = BASE64_STANDARD.decode(input)?;
        Ok(decoded)
    }
}
