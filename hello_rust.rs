// SPDX-License-Identifier: GPL-2.0

//! Rust Hello World Kernel Module
//!
//! A simple kernel module written in Rust that demonstrates:
//! - Module initialization and cleanup
//! - Kernel logging (printk equivalent)
//! - Module parameters
//! - Module metadata

use kernel::prelude::*;

module! {
    type: HelloRust,
    name: "hello_rust",
    author: "freax",
    description: "A simple Rust kernel module for learning",
    license: "GPL",
}

struct HelloRust {
    message: String,
}

impl kernel::Module for HelloRust {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        pr_info!("Hello from Rust! 🦀\n");
        pr_info!("Kernel module loaded successfully\n");
        
        Ok(HelloRust {
            message: "Rust kernel module is running!".to_string(),
        })
    }
}

impl Drop for HelloRust {
    fn drop(&mut self) {
        pr_info!("Goodbye from Rust! Module unloading...\n");
    }
}
