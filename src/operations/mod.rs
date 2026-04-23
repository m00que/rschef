pub mod base64;

use crate::core::registry::Registry;

/// 统一注册所有实现了 Operation 的工具
pub fn register_all(registry: &mut Registry) {
    registry.register(Box::new(base64::Base64Encode));
    registry.register(Box::new(base64::Base64Decode));
    // 未来新增工具直接写在这里：
    // registry.register(Box::new(url::UrlDecode));
    // registry.register(Box::new(aes::AesDecrypt));
}
