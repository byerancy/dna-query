#!/bin/zsh
# 发版：双架构构建 → 签名 → 公证 → staple → 校验 → 收进 dist/
#
# 前提（一次性）见 docs/RELEASE.md，跑之前先 export 四个变量：
#   APPLE_SIGNING_IDENTITY / APPLE_ID / APPLE_PASSWORD / APPLE_TEAM_ID
#
# 这个脚本只负责「造出可以发布的包」，不上传。
# 上传走网页（Releases → Draft a new release），或装 gh 后用 gh release create。
set -euo pipefail
cd "$(dirname "$0")"

APP_NAME="各色DNA位点查询小工具"
DIST="dist"
VERSION=$(python3 -c "import json;print(json.load(open('src-tauri/tauri.conf.json'))['version'])")

die() { print -u2 "✗ $*"; exit 1 }
step() { print "\n▸ $*" }

# ---------------------------------------------------------------- 0. 前置检查
step "检查发版环境"

[[ -n ${APPLE_SIGNING_IDENTITY:-} ]] || die "没设 APPLE_SIGNING_IDENTITY，见 docs/RELEASE.md 第 3 节"
[[ -n ${APPLE_ID:-} ]]            || die "没设 APPLE_ID"
[[ -n ${APPLE_PASSWORD:-} ]]      || die "没设 APPLE_PASSWORD（App 专用密码，不是登录密码）"
[[ -n ${APPLE_TEAM_ID:-} ]]       || die "没设 APPLE_TEAM_ID"

security find-identity -v -p codesigning | grep -q "Developer ID Application" \
  || die "钥匙串里没有 Developer ID Application 证书（只有 Apple Development 不行）"

rustup target list --installed | grep -q x86_64-apple-darwin \
  || die "缺少 Intel 编译目标，先跑：rustup target add x86_64-apple-darwin"

# 版本号与最新 tag 对不上时提醒：文件名、tag、官网版本会互相打架
if git describe --tags --exact-match >/dev/null 2>&1; then
  TAG=$(git describe --tags --exact-match)
  [[ "$TAG" == "v$VERSION" ]] || die "tag 是 $TAG，但 tauri.conf.json 的 version 是 $VERSION"
else
  print -u2 "⚠️  当前提交没有 tag，发布前记得 git tag v$VERSION"
fi

rm -rf "$DIST"
mkdir -p "$DIST"

# ---------------------------------------------------------------- 1. 构建
# 两个架构必须分别构建：公证是按二进制算的，签一份不等于另一份也签了
# 只构建 .app：Tauri 自带的 bundle_dmg.sh 在新版 macOS 上会失败
# （它用 grep 解析设备名，disk11s 被当成正则，报「括号不匹配」），
# DMG 由下面的 hdiutil 自己打，可控且没有这个坑。
for TARGET in aarch64-apple-darwin x86_64-apple-darwin; do
  step "构建 $TARGET（含签名与公证，首次可能要等几分钟）"
  npx tauri build --target "$TARGET" --bundles app
done

# ---------------------------------------------------------------- 2. 校验
step "校验签名与公证"

for TARGET in aarch64-apple-darwin x86_64-apple-darwin; do
  APP="src-tauri/target/$TARGET/release/bundle/macos/$APP_NAME.app"
  [[ -d "$APP" ]] || die "找不到产物：$APP"

  codesign --verify --deep --strict "$APP" 2>/dev/null \
    || die "$TARGET 签名校验不通过"

  codesign -dv --verbose=4 "$APP" 2>&1 | grep -q "Signature=adhoc" \
    && die "$TARGET 还是 ad-hoc 签名，说明环境变量没生效"

  spctl -a -vvv -t exec "$APP" 2>&1 | grep -q "Notarized Developer ID" \
    || die "$TARGET 没有通过公证（spctl 不认）"

  xcrun stapler validate "$APP" >/dev/null 2>&1 \
    || die "$TARGET 的公证凭证没 staple 进包里"

  print "  ✓ $TARGET"
done

# ---------------------------------------------------------------- 3. 收集
step "收进 $DIST/"

# 后缀用「AppleSilicon / Intel」而不是 aarch64 / x86_64：
# 下载的人是各色用户，不是开发者，「关于本机」里写的就是「芯片 Apple M2 / Intel Core i5」
for TARGET in aarch64-apple-darwin x86_64-apple-darwin; do
  case $TARGET in
    aarch64-*) SUFFIX="AppleSilicon" ;;
    x86_64-*)  SUFFIX="Intel" ;;
  esac
  APP="src-tauri/target/$TARGET/release/bundle/macos/$APP_NAME.app"
  DMG="$DIST/${APP_NAME}_${VERSION}_${SUFFIX}.dmg"
  STAGE=$(mktemp -d)
  cp -R "$APP" "$STAGE/"
  ln -s /Applications "$STAGE/Applications"      # 拖拽安装用的快捷方式
  hdiutil create -volname "$APP_NAME" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null \
    || die "$TARGET 的 dmg 创建失败"
  rm -rf "$STAGE"

  # 挂上去验一遍：用户拿到手就是这个状态
  MP=$(hdiutil attach "$DMG" -nobrowse -readonly | grep -o "/Volumes/.*" | head -1)
  spctl -a -vvv -t exec "$MP/$APP_NAME.app" 2>&1 | grep -q "Notarized Developer ID" \
    || { hdiutil detach "$MP" >/dev/null 2>&1; die "$TARGET：dmg 里的 app 没通过公证校验"; }
  hdiutil detach "$MP" >/dev/null 2>&1
done

(cd "$DIST" && shasum -a 256 *.dmg > SHA256SUMS.txt)

step "产物"
ls -lh "$DIST"
print "\nSHA256："
cat "$DIST/SHA256SUMS.txt"

# ---------------------------------------------------------------- 4. 下一步
cat <<EOF

下一步（脚本不代劳，避免误发）：
  1. 先在一台干净机器上双击 dmg 试装，确认没有「无法验证开发者」
  2. 确定仓库已改为 Public（私有仓库的 Release 别人下不了）
  3. GitHub → Releases → Draft a new release → 选 tag v$VERSION
     → 上传 $DIST/*.dmg → Publish
     ⚠️ 存成草稿或勾 pre-release，官网的 /releases/latest 会 404
EOF
