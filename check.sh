#!/bin/zsh
# 改完代码先跑这个。三件事：JS 语法、解析器行为、Rust 逻辑与编译。
# 任何一项失败都会立刻停下并返回非零退出码。
set -e
cd "$(dirname "$0")"

step() { printf "\n\033[1m▸ %s\033[0m\n" "$1" }

step "JS 语法"
for f in ui/app.js ui/about-md.js ui/config.js; do
  node --check "$f"
  echo "  ✓ $f"
done

step "关于页解析器"
node ui/tests/parser.test.js

step "Rust 单元测试"
if (cd core && cargo test --quiet); then
  echo "  ✓ 通过"
else
  echo "  ✗ 单元测试未通过"
  exit 1
fi

step "编译检查"
cargo check --quiet --manifest-path src-tauri/Cargo.toml
echo "  ✓ 编译通过"

printf "\n\033[32m全部通过\033[0m\n"
