use crate::core::registry::Operation;
use anyhow::Result;

pub struct Base64Encode;

impl Operation for Base64Encode {
    fn name(&self) -> &'static str {
        "base64_encode"
    }

    fn description(&self) -> &'static str {
        "Encode input data to Base64 format."
    }

    fn execute(&self, input: &[u8]) -> Result<Vec<u8>> {
        // MVP 阶段：直接返回输入的字节，后续引入 base64 crate 替换
        let mut output = b"Mock Base64 Output for: ".to_vec();
        output.extend_from_slice(input);
        Ok(output)
    }
}
