#!/bin/zsh
# 重新编译并打开 App。
# 注意：Tauri 会把前端资源烘进二进制，且对 ui/ 的改动不会自动触发重编，
# 所以每次都要先清掉 dna-query 的构建产物，否则改的界面不会生效。
set -e
cd "$(dirname "$0")"

pkill -x dna-query 2>/dev/null || true
rm -rf src-tauri/target/release/build/dna-query-*

npx tauri build

APP="src-tauri/target/release/bundle/macos/各色DNA位点查询小工具.app"

# 装到系统应用目录：日常从启动台 / 聚焦打开的就是最新版。
# 只保留这一份，避免 target 里那份变旧以后被误开。
DEST="/Applications"
[ -w "$DEST" ] || DEST="$HOME/Applications"
mkdir -p "$DEST"
rm -rf "$DEST/DNA位点查询.app"          # 旧名字的残留，一并清掉
rm -rf "$DEST/各色DNA位点查询小工具.app"
ditto "$APP" "$DEST/各色DNA位点查询小工具.app"

open "$DEST/各色DNA位点查询小工具.app"
echo "已安装到 $DEST/各色DNA位点查询小工具.app"
