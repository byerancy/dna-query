# 发布前检查

每次发版前逐条过一遍。带 ⚠️ 的是发出去就很难收回的。

## 关闭开发者工具

正式版不该带 WebView 检查器：小白用户误触后满屏代码，观感是「产品没做完」，
甚至会被误认为「这是在浏览器里传数据」。

- [ ] `src-tauri/Cargo.toml`：`tauri = { version = "2", features = [] }`（去掉 `"devtools"`）
- [ ] `src-tauri/src/main.rs`：删掉 `open_devtools` 函数，以及 `invoke_handler` 里的注册
- [ ] `ui/app.js`：删掉 ⌥⌘I 的 keydown 监听
- [ ] 全文搜一遍 `inspect` / `开发者工具` / `Network 面板`，清掉宣传文案
      （README「核对它的隐私声明」一节、官网、应用内提示都算）

## 版本与产物

- [ ] `src-tauri/tauri.conf.json` 的 `version` 与 git tag 一致
- [ ] 界面有改动的话，重新截图：`docs/*.png`、`site/public/screenshots/*.png`
- [ ] `./rebuild.sh` 从头构建一次，确认新包能正常启动、能查到结果

## 签名与公证（Developer ID 批下来之后）

- [ ] 证书导出为 `.p12`，配置 `APPLE_SIGNING_IDENTITY`
- [ ] 公证凭据：`APPLE_ID` / `APPLE_PASSWORD`（App 专用密码）/ `APPLE_TEAM_ID`
- [ ] `npx tauri build` 走完签名 + 公证，`xcrun stapler staple` 装订
- [ ] `codesign --verify --deep --strict --verbose=2` 通过
- [ ] 本地先测：`xattr -dr com.apple.quarantine` 之前的状态下双击能开

## 发布

- [ ] 打 tag，传 GitHub Releases，附变更说明
- [ ] 官网「下载」按钮指向 `/releases/latest`
- [ ] 装一份到干净环境（另一台机器或新用户账户）确认首启无警告
