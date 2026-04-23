use anyhow::Result;
use std::collections::HashMap;
#[allow(dead_code)]
pub trait Operation: Send + Sync {
    fn name(&self) -> &'static str; //唯一标识符
    fn description(&self) -> &'static str; // 描述for search
    fn execute(&self, input: &[u8]) -> Result<Vec<u8>>; //执行逻辑
}
//注册核心
pub struct Registry {
    operations: HashMap<&'static str, Box<dyn Operation>>,
}
#[allow(dead_code)]
impl Registry {
    pub fn new() -> Self {
        Self {
            operations: HashMap::new(),
        }
    }

    /// 注册一个新工具
    pub fn register(&mut self, op: Box<dyn Operation>) {
        self.operations.insert(op.name(), op);
    }

    /// 根据名称获取工具
    pub fn get(&self, name: &str) -> Option<&Box<dyn Operation>> {
        self.operations.get(name)
    }

    /// 获取所有已注册工具的列表（用于搜索）
    pub fn list_all(&self) -> Vec<&Box<dyn Operation>> {
        self.operations.values().collect()
    }
}
