# 更新索引

`app.json` 是客户端「检查更新」读取的索引文件，由本仓库的 `main` 分支经 GitHub raw 分发：

- `schema`：索引格式版本，当前为 `1`。
- `app.repo`：安装包所在的 GitHub 仓库（`owner/repo`）。
- `app.forceUpdate`：`stable` / `beta` 通道的强制更新策略，留空表示不强制。

发布新版本：在 `Mr-huzhifei/Huzfapi` 的 GitHub Releases 上发布 `v<版本>`，把各平台安装包与 `.sha256` 摘要作为 Release 资产上传；客户端通过 GitHub Releases API 读取版本、发布说明与资产摘要，安装前独立核验 SHA-256。
