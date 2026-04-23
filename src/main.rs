mod core;
mod operations;

use crate::core::registry::Registry;
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::io::{self, Read, Write};

#[derive(Parser)]
#[command(
    name = "rschef",
    version = "0.1.0",
    about = "A fast, local-first cyber tool"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Search for available operations
    Search {
        /// Keyword to search for (leave empty to list all)
        #[arg(default_value = "")]
        query: String,
    },
    /// Execute a specific operation
    Exec {
        /// The name of the operation to run (e.g., base64_encode)
        operation: String,

        /// Direct string input (if not provided, reads from stdin)
        #[arg(short, long)]
        input: Option<String>,
    },
}

fn main() -> Result<()> {
    // 1. 初始化并注册所有工具
    let mut registry = Registry::new();
    operations::register_all(&mut registry);

    // 2. 解析命令行参数
    let cli = Cli::parse();

    // 3. 路由分发
    match cli.command {
        Commands::Search { query } => {
            let tools = registry.list_all();
            println!("[*] Available operations matching '{}':", query);
            for tool in tools {
                if query.is_empty()
                    || tool.name().contains(&query)
                    || tool.description().contains(&query)
                {
                    println!("  - {:<20} : {}", tool.name(), tool.description());
                }
            }
        }
        Commands::Exec { operation, input } => {
            // 获取工具
            let tool = match registry.get(&operation) {
                Some(t) => t,
                None => {
                    anyhow::bail!(
                        "Operation '{}' not found. Use 'rschef search' to find available operations.",
                        operation
                    );
                }
            };

            // 获取输入数据
            let input_data = if let Some(text) = input {
                text.into_bytes()
            } else {
                let mut buffer = Vec::new();
                io::stdin().read_to_end(&mut buffer)?;
                buffer
            };

            // 执行核心逻辑
            let output = tool.execute(&input_data)?;

            // 打印结果 (标准输出)
            // 注意：如果是二进制数据，直接转 String 会报错。这里为了 MVP 先简单处理。
            let result_str = String::from_utf8_lossy(&output);
            println!("{}", result_str);
            io::stdout().flush()?;
        }
    }

    Ok(())
}
