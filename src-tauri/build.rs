//! 构建脚本：除了 Tauri 自己的准备，还负责生成外链白名单。
//!
//! 白名单不手写——它直接扫 `ui/` 里出现的所有 https 链接。
//! 理由：`open_url` 命令能拉起浏览器，必须限定范围；但手写列表一定会漏，
//! 加个产品或换官网域名时忘记登记，用户点了就是「不支持的链接」。
//! 扫描的是随包发布的界面文件，等于「界面上能看到的链接才允许打开」。

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    tauri_build::build();

    let ui = Path::new("../ui");
    let mut hosts = BTreeSet::new();
    walk(ui, &mut hosts);

    let mut code = String::from("// 由 build.rs 生成：ui/ 中出现过的所有 https 域名\n");
    code.push_str("pub const ALLOWED_HOSTS: &[&str] = &[\n");
    for host in &hosts {
        code.push_str(&format!("    \"{host}\",\n"));
    }
    code.push_str("];\n");

    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("allowed_hosts.rs");
    fs::write(out, code).expect("写入白名单失败");

    // ui/ 变了就重新扫描
    println!("cargo:rerun-if-changed=../ui");
}

fn walk(dir: &Path, hosts: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, hosts);
            continue;
        }
        // 只扫文本类文件，图片里不可能有链接
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "html" | "js" | "md" | "json" | "css" | "txt") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        for host in extract_hosts(&text) {
            hosts.insert(host);
        }
    }
}

fn extract_hosts(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(idx) = rest.find("https://") {
        let tail = &rest[idx + "https://".len()..];
        let end = tail
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-'))
            .unwrap_or(tail.len());
        let host = &tail[..end];
        if host.contains('.') {
            out.push(host.to_string());
        }
        rest = &tail[end..];
    }
    out
}
