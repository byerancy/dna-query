# 发布前检查

每次发版前逐条过一遍。带 ⚠️ 的是发出去就很难收回的。

---

## 0. 先判断：这次要不要签名

签名和公证**只解决「别人能不能顺利打开」**，跟你自己能不能跑没关系。

| 场景 | 要签名吗 | 怎么做 |
| --- | --- | --- |
| 自己本机日常用 | 不用 | `./rebuild.sh`，ad-hoc 签名，随便改 |
| 发给朋友试 | 要 | 走下面的签名 + 公证 |
| 挂到 GitHub Releases | 要 | 同上，双架构各出一份 |

**关键**：`.app` 里任何一个字节变了，签名就失效。改一个颜色、改一个字、换一个图标，
都必须重新构建 + 重新签名 + 重新公证——因为这已经是一个新的二进制。

所以节奏应该是：**先把细节改到满意，最后一次性走签名流程**，
而不是每改一处就跑一遍（第一次公证 5–20 分钟，之后通常 1–3 分钟）。

日常迭代期间不要配签名环境变量，`rebuild.sh` 出来的就是自用版本。

---

## 1. 关闭开发者工具

正式版不该带 WebView 检查器：小白用户误触后满屏代码，观感是「产品没做完」，
甚至会被误认为「这是在浏览器里传数据」。

- [ ] `src-tauri/Cargo.toml`：`tauri = { version = "2", features = [] }`（去掉 `"devtools"`）
- [ ] `src-tauri/src/main.rs`：删掉 `open_devtools` 函数，以及 `invoke_handler` 里的注册
- [ ] `ui/app.js`：删掉 ⌥⌘I 的 keydown 监听
- [ ] 全文搜一遍 `inspect` / `开发者工具` / `Network 面板`，清掉宣传文案
      （README、官网、应用内提示都算）

## 2. 版本与产物

- [ ] `src-tauri/tauri.conf.json` 的 `version` 与 git tag 一致
- [ ] ⚠️ `ui/config.js` 的 `siteUrl` 指向**已经发布**的官网。现在填的是占位地址，
      站点还没上线；发布前要么先部署站点，要么临时把首页 footer 的「官网与更新说明」入口摘掉——
      点了打不开比没有入口更糟
- [ ] 界面有改动的话，重新截图：`docs/*.png`、`site/public/screenshots/*.png`
- [ ] `./rebuild.sh` 从头构建一次，确认新包能正常启动、能查到结果
- [ ] `./check.sh` 全绿

## 3. 签名与公证

### 一次性准备（只做一次）

- [ ] 钥匙串里有 `Developer ID Application: <姓名> (<TEAMID>)`
      验证：`security find-identity -v -p codesigning` 不能是 `0 valid identities found`
- [ ] 装了 Apple 中间证书 `Developer ID Certification Authority`
      （缺它证书会显示 not trusted；从 https://www.apple.com/certificateauthority/ 下）
- [ ] 生成 App 专用密码：appleid.apple.com → 登录与安全 → App 专用密码
      **只显示一次**，当场存进密码管理器
- [ ] `rustup target add x86_64-apple-darwin`（Apple Silicon 上出 Intel 版必需）

### 每次发版

```bash
export APPLE_SIGNING_IDENTITY="Developer ID Application: <姓名> (<TEAMID>)"
export APPLE_ID="<Apple ID>"
export APPLE_PASSWORD="<App 专用密码，带连字符>"
export APPLE_TEAM_ID="<TEAMID>"
export HTTPS_PROXY="http://127.0.0.1:7892"   # 网络直连 Apple 不稳时用
```

- [ ] Apple Silicon 版：`npx tauri build --target aarch64-apple-darwin --bundles dmg`
- [ ] Intel 版：`npx tauri build --target x86_64-apple-darwin --bundles dmg`
- [ ] ⚠️ 两份都要各自走完公证，不能只签一份

产物位置：

```
src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/*.dmg
src-tauri/target/x86_64-apple-darwin/release/bundle/dmg/*.dmg
```

## 4. 校验（三条都要过）

```bash
APP="/Applications/各色DNA位点查询小工具.app"

codesign -dv --verbose=4 "$APP" 2>&1 | grep -E "Authority|Signature"
spctl -a -vvv -t install "$APP"
xcrun stapler validate "$APP"
```

| 期望 | 不通过说明 |
| --- | --- |
| `Authority=Developer ID Application: ...` 且**没有** `Signature=adhoc` | 没签上 |
| `accepted` + `source=Notarized Developer ID` | 没公证，或公证没 staple 回来 |
| `The validate action worked!` | staple 失败 |

## 5. 发布

- [ ] ⚠️ **GitHub 仓库已改为 Public**。私有仓库的 Release 资产别人下载不了，
      而你是所有者，看自己的仓库一切正常，最容易忘的就是这一步
- [ ] ⚠️ 公开前扫一遍历史里有没有误提交的密钥（证书、App 专用密码、token）
- [ ] ⚠️ 打 tag，传 GitHub Releases，附变更说明
- [ ] 官网「下载」按钮指向 `/releases/latest`
- [ ] 装一份到干净环境（另一台机器或新用户账户）确认首启无警告
- [ ] 下载后**不要**执行 `xattr -dr com.apple.quarantine`——公证过的包双击就能开；
      需要用这条命令才能开的，说明公证没生效

---

## 附：几个容易搞混的概念

**公证 ≠ App Store 审核。**
公证（notarization）是自动化的安全扫描：验证签名、检查二进制里有没有已知恶意特征，
不做功能审查、不读业务逻辑、不评审代码质量。上架 App Store 才是人工审核 + 私有 API 检查。
这个产品走站外分发，不经过 App Review。

**`.p12` 只有 CI 或换机器时才需要。**
本机签名用钥匙串里的证书即可。`.p12` 是「证书 + 私钥」的加密容器，
导出后等于把签名权交出去，别进 git、别乱传。

**换签名身份会让 TCC 权限重问一次。**
从 ad-hoc 换成 Developer ID 后，系统识别的应用身份变了，`~/Documents` 授权会重新弹一次。
之后因为证书固定，重编译不再重复索权——这是签名对自用体验最实际的改善。
