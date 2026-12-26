---
name: release-flow
description: Huzfapi（workbuddy）仓库的协作与发版规范 —— 分支落脚点、合并 PR 与回复 Issue 的署名、版本号递增、主程序正式版与 beta 预发布流程、独立 WASM 插件发版流程、源码 / 构建 / 官网与 CDN 分发体系分工、构建仓库迁移、发版验收与排错。凡是涉及切分支、给 PR 选 base、合并 PR、回 Issue/PR、改版本号、写更新日志、打 tag、挂 GitHub Release、发 beta 版、发布 WASM 插件、改 CI 工作流、配签名 secret、换构建仓库、排查发版失败时，都先按本 Skill 执行 —— 即使对方没提「发版」「分支」这类字眼。
---

# Huzfapi 协作与发版规范

> **Huzfapi fork 说明**：本仓库使用 `Mr-huzhifei/Huzfapi` 作为源码与更新仓库，客户端的「检查更新」走该仓库的 GitHub Releases（索引见 `updates/app.json`）。主程序已经在源码仓库直接打包，`.github/workflows/build.yml` 在 tag 上构建 macOS、Windows、Linux 桌面包和 Linux / Windows 服务端包，并由同一工作流上传 Release；不再使用 `repository_dispatch` 或独立主程序构建仓库。手机包由 `.github/workflows/mobile-packages.yml` 手动运行，Android 需要四个签名 secret，iOS 产出未签名 IPA。
>
> 下文涉及 `${BUILD_REPO}`、`publish-installers.yml`、官网后台、CDN 和 Docker Hub 的段落是上游部署模板，除非当前仓库另行配置，不要把它们当作本 fork 主程序的执行路径。插件仓库的独立 WASM 发版规则仍适用。署名、版本号与更新日志的两条人工红线照常适用。

> 下文的独立站、镜像和构建仓库变量仅为上游部署模板。使用前核实实际地址。插件校验脚本需要 `HUZFAPI_PLUGIN_BUILD_REPO`、`HUZFAPI_PLUGIN_CATALOG_URL` 和有权限的构建账号。

覆盖两类工作：**日常协作**（分支落脚点、PR 署名、Issue 落款，第 1–3 节）与**发版**（版本号、更新日志、主程序与 WASM 插件发版、官网 CDN 分发、验收，第 4–7 节），排错见第 8 节。

## 0. 两条人工红线（必须停下等确认）

下列两件事**必须由人先审过、明确点头**，代理才能继续；可以准备草稿、可以列依据，不能自己拍板往下走：

1. **发版**：进入发版流程（改版本号、建发布提交、推 main / beta、打 tag、挂 Release）之前，先把版本号与「这次要发什么」讲清楚，等用户确认。**未经确认不得推任何分支或 tag** —— tag 一旦推出去就会触发构建、产出公开的安装包与镜像，收不回来。
2. **更新日志**：写好的日志（发布提交的提交信息，同时也是 GitHub Release 正文）必须先给用户逐条过目。用户要求改措辞、增删条目、调整分类前缀时，按反馈改完要**再确认一次**，不能因为「改得不多」就直接提交。

一次发版里两条同时适用：既要有版本号的确认，也要有日志的确认；用户说「继续」之后才动手。**若本次同时涉及主程序与多个独立单包 WASM 插件联动发版**，不必逐个包反复打断询问：先把「主程序目标版本号 + 有改动需要发布的单包插件清单及各自版本号」连同各自的更新日志草稿合并整理成一张总览表交由用户一次性过目；有修改则改后合并再确认，全部拍板后再按仓库依赖顺序推进。

### 发版全程持续盯守（必须跟到完全结束）

一旦用户确认并推送 tag 触发发版（正式版、beta 预发布版或独立插件均适用），**代理不得在推完 tag 或看到流水线刚起跑时就中途结束任务**，必须全程持续盯守直到本次发版彻底完成并通过验收：

- **跟进方式**：使用定时复查（如 `schedule` 定时器，切勿用 `sleep` 阻塞或高频空轮询）分阶段持续跟踪，直到所有相关任务全部结束：
  1. 主程序检查本仓库 `build` 的版本预检、前端复现检查、Rust 测试和所有平台构建；插件另查各自的 `wasm-build.yml` / `task-build.yml` / `collector-build.yml`。
  2. 主程序检查 `publish` 调用的 `release.yml`：清单生成、草稿上传、回读比较和公开状态。插件按独立构建仓库的工作流跟进。
  3. 核对已公开的发布页、版本通道、七个包、七份 SHA-256 和一份清单。额外的镜像、站点与插件目录仅在启用时核对。
- **异常处理**：盯守过程中若发现任一环节失败、超时或卡住，第一时间拉取失败日志定位原因，按第 5 / 8 节规程补跑或向用户明确汇报排查结论，不把半成品或未验证的发版留给用户自己查。

## 0.5 本 fork 的源码、打包与更新路径

主程序源码、打包和 GitHub Release 都在 `Mr-huzhifei/Huzfapi` 完成。手动运行 `build.yml` 只生成 Actions artifacts 及清单。推送 `v*` 标签时，版本、前端、Rust 测试和五类构建作业全部通过后，才由 `build.yml` 调用 `release.yml` 验包并发布。`release.yml` 不再单独监听标签。

```text
git push origin vX.Y.Z
  └─ build.yml         版本预检、前端检查、Rust 测试
       ├─ macOS / Windows / Linux 桌面包
       ├─ linux-server amd64 / arm64
       ├─ windows-server amd64
       └─ publish → release.yml → 七包校验 → 草稿上传 → 回读比较 → 公开
```

手机端不在 tag 主流程中自动构建。配置 Android 签名 secret 后，手动运行 `mobile-packages.yml` 可生成 `Huzfapi-<版本>.apk` 与校验文件；iOS 任务生成未签名 `Huzfapi-<版本>.ipa`，使用者需要自行重签。测试或手动构建不会自动创建 Release。

客户端更新优先读取 `updates/app.json`，并以本仓库 GitHub Releases 作为兜底。插件仓库的 WASM 发版仍按各自仓库的工作流和标签规则执行。下方涉及独立构建账号、官网后台、CDN 或镜像的内容只在这些服务已实际配置时适用。
## 1. 分支落脚点：日常只碰 beta，发版才动 main

| 分支 | 角色 | 什么时候动它 |
|---|---|---|
| `beta` | 集成分支（默认落脚点） | 日常修改、合并 PR、解冲突 —— 一律先到这里 |
| `main` | 发版分支 | 只在构建发版时：切 main、把 beta 合进来、打 tag |

- **合并 PR 时 base 选 `beta`**，不要选 `main`。合进 `main` 等于把还没发布的改动提前塞进发版分支；之后还得反过来把 main 合回 beta，平白多一次合并提交、多一次冲突机会。已经把 PR 开成 base=main 的，先在 PR 页面把 base 改成 `beta` 再合。
- **本地改动也提交到 `beta`**（写代码、改文档、解冲突都算），推 `origin/beta`；合并结果的核对、构建自检都在 beta 上做完。
- **只有正式发版才切 `main`**：`git switch main` → 把 beta 合进来 → 写发布提交、推 main、打 tag；tag 必须落在 `main` 上。发完版 beta 再把 main 合回来，两边保持一致。
- **不要自作主张选落脚分支**：用户没说要发版，就不要往 `main` 提交 / 推送，也不要把 PR 的 base 改成 `main`。
- beta 版（预发布）是唯一例外：不切 `main`，tag 直接落在 `beta` 分支自己身上（见第 6 节）。

## 2. 合并 PR：保留贡献者署名

合并贡献者的 PR 时，提交作者（author）必须还是贡献者本人 —— 这直接决定对方能不能进仓库首页 Contributors 名单、贡献图里有没有这一笔。署名是贡献者应得的东西，不该因为合并方式丢掉。

GitHub 的归属规则只有一条：**提交头里的 author 邮箱出现在某个账号已验证的邮箱列表里，这次提交就算那个账号的**；否则记成匿名条目，不进 Contributors。另有两条口径：统计只认默认分支（本仓库 `main`），合并提交与空提交不计入。

- **默认用 GitHub 网页上的合并按钮**（`Merge pull request` / `Squash and merge` / `Rebase and merge`）：三种都会保留原作者为 author；squash 时 PR 里的多位作者会一并进 co-author 名单。
- **禁止「本地摘取重提」**：把对方的改动拷过来自己提交（本地 `git merge --squash` 后自己 commit、重抄一遍改动、或改了 author 再提交）都不行 —— 这样 author 是合并者，贡献者的署名在 GitHub 侧完全不可见。本仓库历史上出现过这种情况，别再来一次。
- **确实要在本地处理时**（有冲突要解、要顺带调整），必须把署名带上：单个原作者用 `git commit --author="原作者 <原作者邮箱>"`；一个提交里有多个人的工作，在提交信息末尾加 trailer `Co-authored-by: 名字 <邮箱>`。
- **摘除 AI 的 co-author trailer**：贡献者提交信息末尾的 `Co-Authored-By: Claude Code <…>` 这类 AI trailer，合并时一律删除 —— GitHub 会把它渲染成共同作者，进了 `main` 就出现在 Contributors 名单里，而 AI 不是贡献者。只删 trailer 行本身，author 与其余提交信息逐字保留；正文里对 AI 产品的**技术性提及**（「支持 Claude Code 客户端」「Claude 兼容端点」之类）与此无关，不动。摘除动的是已合入分支的历史，趁合并后、发版前尽早做（`git filter-branch --msg-filter` 摘行后 force-push），拖到发版后就得重写 `main`。
- **邮箱必须能对上账号**：用对方 GitHub 账号里**已验证**的地址；对方想保密就用 GitHub 给的 `ID+用户名@users.noreply.github.com`（在对方账号的 Emails 设置里查）。内网地址、`user@机器名` 这类邮箱永远关联不上账号，提交会被记成匿名。
- 合并后顺手核对一次：`git log --format='%an <%ae>' -1 <合并提交>`，或在 PR 页面看 commit 旁的头像是否指向原作者。

## 3. 回复 Issue / PR：标明 AI 来源

**由 AI 代理发出（含代笔）的每一条 Issue / PR 回复，末尾都要单独一行写明来源。** 收件人有权知道自己在跟谁说话 —— 与第 2 节的署名是同一条道理：**谁说的写谁**。

按回复语言选择对应的一行固定落款，逐字照用（**不加任何表情符号**，别改写成「机器人」「助手」这类含糊说法，也不要中英文混放两行）：

- **中文回复**：`本条回复由 AI Agent 生成`
- **英文回复**：`Generated by an AI agent.`

- **位置**：整条回复的最后一行，单独成段（前留一个空行）；不要塞进正文段落、列表项、引用块或代码块里 —— 引用别人的话时，落款落在自己的话之后。
- **代理自己新建的 Issue / PR**，正文末尾同样按正文语言加上对应的一行。
- **代笔也算**：人在对话里让代理转达（哪怕逐字）一段话，落款照加 —— 它描述的是「这条回复是谁发出去的」，不是「谁构思的」。
- 只约束 Issue / PR **回复**（评论、review 意见、关闭 / 合并说明）。提交信息不追加这一行，署名口径见第 2 节。

## 4. 版本号

- 版本号形如 `X.Y.Z`（如 `2.7.2`），日常小版本「递增 0.01」= 末位 +1（如 `2.7.8` → `2.7.9`）。
- **递增幅度以用户要求为准**：默认用上面的「递增 0.01」；用户另有要求时（如「这次递增 0.1」）一律听用户的，按用户指定的幅度算出新版本号，不要自作主张套用默认幅度。
- **版本号要同步改 6 处**（缺一处会导致安装包与显示版本对不上）：
  1. `package.json`（根）
  2. `desktop-tauri/package.json`
  3. `desktop-tauri/src-tauri/Cargo.toml`
  4. `desktop-tauri/src-tauri/tauri.conf.json`
  5. `desktop-tauri/src-tauri/server/Cargo.toml`
  6. `desktop-tauri/mobile/package.json` —— 手机端安装包与手机网页端 `APP_VERSION` 都从这里读：Android 的 `versionName` / `versionCode` 由 `android/variables.gradle` 读它（`versionCode` 由 semver 折算，只增不减，见该文件注释）；iOS 的 `MARKETING_VERSION` 由 `mobile-packages.yml` 的 ios job 读它并传给 xcodebuild；构建手机前端时 `desktop-tauri/mobile/vite.config.ts` 还会把 `__APP_VERSION__` 编进 `desktop-tauri/ui/m/mobile.js` 并更新 `desktop-tauri/ui/sw.js` 的缓存哈希。不改它两端的包与手机网页都还是旧版本号，产物名 `Huzfapi-<版本>.apk` / `.ipa` 也取自这里
- **改完第 6 处，必须同时做两件事**：
  1. **同步更新 `desktop-tauri/mobile/package-lock.json` 两处 `version`**（文件顶层的 `"version"` 与 `packages[""].version`）。`npm ci` 对这两处不一致是**静默容忍**的（实测不会报错，也不会自动改），漏改 CI 照绿，但仓库里会留下版本号不一致的 lock 文件，下次谁跑 `npm install` 又会把它改回来，平白多出一个无关 diff（桌面端 `desktop-tauri/package-lock.json` 本来落后，不随发版改）。
  2. **重跑一次 `npm run mobile:build`**，让 `desktop-tauri/ui/m/` 与 `desktop-tauri/ui/sw.js` 跟着重编；CI 的 `.github/workflows/frontend-artifacts.yml` 会逐字节核对构建产物，漏编这一步会导致该检查直接失败。
- 服务端 / 桌面端应用内「关于」与更新检查读的是 `env!("CARGO_PKG_VERSION")`（第 5 处），改完跑一次 `cargo check` 让 `Cargo.lock` 跟着刷新；手机端网页「关于 / 更新检查」则读取 `mobile/package.json` 注入的 `APP_VERSION`（系统「应用信息」与发布包名亦取自该处）。
- **推荐直接使用主程序准备脚本**：先运行 `node scripts/prepare-release.mjs`（或 `npm run release:prepare`）查看 6+2 处版本一致性、工作区状态及上一个 tag 以来的提交摘要；确认版本号后运行 `node scripts/prepare-release.mjs <目标版本 | next-beta | patch | graduate>` 一次性同步全部 6+2 处版本号并自动执行 `cargo check` 与 `npm run mobile:build`（若同时改了桌面 UI 或多语言，可加 `--full-frontend`）。该脚本只改本地文件与构建产物，不会自动提交或推送。
- **顺手过一遍安装文档**：安装说明已经从 README 搬进 `docs/install.md`（README 只留速查表 + 一个链接），另有 5 份译文 `docs/install.{en,zh-Hant,ja,ko,pt-BR}.md`，六份内容一一对应。凡是这次改动碰到了**安装 / 升级 / 卸载步骤、产物体名、默认端口、环境变量、安装脚本参数**，六份都要同步改；README 速查表受影响时也一起改。
- **README 语言落点**：根 `README.md` 是**简体中文**（GitHub 默认展示），英文版在 `docs/README.en.md`，`docs/README.zh-CN.md` 是中文源副本，其余为 `docs/README.{zh-Hant,ja,ko,pt-BR}.md`。中文仍是文案源语言，支持矩阵等六份要同步的内容改完记得同步根 README 与英文版（两者内容一致，只是相对链接按各自目录层级调整）。

## 5. 正式版发版流程（本 fork）

主程序在源码仓库直接打包，执行入口是 `.github/workflows/build.yml`。本节覆盖主程序，独立 WASM 插件仍按第 6.5 节执行。

1. 先运行 `git status --short` 和 `npm run check:packaging`，确认版本号六处一致、工作区没有无关改动，桌面端与服务端包路径通过检查。
2. 按第 0 节两条人工红线，先让用户确认目标版本号和完整更新日志。确认前只准备文件和本地检查，不提交、不推送、不打 tag。
3. 正式发版时将 beta 合入 main，使用 `node scripts/prepare-release.mjs <目标版本>` 同步六处版本号、手机端 lock 文件和前端产物，然后重新运行 `npm run check:packaging`。版本号变更后还要运行 `cargo check` 与 `npm run mobile:build`，确保 Cargo.lock、手机网页产物和 service worker 缓存哈希同步。
4. 用户确认版本号和日志后，在对应分支提交并推送，再推送指向同一提交的 `vX.Y.Z` 标签。`build` 工作流核对完整的版本及文件名、每个包的 SHA-256，生成 `Huzfapi-<版本>-manifest.md`。草稿附件与本地产物逐字节一致才公开；失败时排查并重跑。重跑不会覆盖已公开的附件。
5. 持续跟到 `build` 的所有 job 和 `publish` 完成。手动运行 `mobile-packages.yml` 只用于需要 Android / iOS 包的场景，不会自动挂到 Release。Android 需要四个稳定签名 secret，iOS 产物未签名，必须明确告知使用者重签要求。
6. 验收 Release 附件、包名、校验文件和安装文档。桌面端应有 macOS DMG、Windows NSIS EXE、Linux deb / AppImage，服务端应有 `huzfapi-server-linux-{amd64,arm64}.tar.gz` 与 `huzfapi-server-windows-amd64.zip`，每个包旁边都有 `.sha256`。确认客户端的 `updates/app.json` 已指向这次 Release 后再对外宣布完成。

构建脚本不会自动递增版本号，也不会替用户确认更新日志。人工补发需要先完成第 0 节确认，检出目标标签对应的提交，再执行 `bash scripts/release.sh vX.Y.Z <build-run-id>`。运行记录必须匹配该提交，且具备所有包和已验收的 `package-manifest`。脚本只操作当前构建仓库，不再镜像到第二个仓库或混用手机工作流的附件。
## 6. beta 版（预发布）

应用里有「设置 → 软件更新 → 更新设置 → **加入 beta 版**」开关：**打开的人才收到 beta 更新，没打开的人只看正式发布。**

beta 版不是另一条流水线，而是第 5 节流程的一个变体 —— 唯一结构差别是「**从 `beta` 分支打带预发布后缀的 tag**」，提交、tag、Release、验收逐字照旧。第 0 节的两条红线同样适用。

```bash
# 1. 在 beta 分支上动手（beta 版不碰 main）
git switch beta && git pull
git status --short          # 必须为空

# 2. 六处版本号与 desktop-tauri/mobile/package-lock.json 两处一起改成「与 tag 逐字一致」的形态：
#    tag 打 v3.1.0-beta.1 → 全部写 3.1.0-beta.1（清单见第 4 节）
cargo check                 # 顺带刷新 Cargo.lock
npm run mobile:build        # 同步 ui/m/mobile.js (__APP_VERSION__) 与 ui/sw.js 哈希

# 3. 提交并推 beta 分支（提交信息 = 这次的 beta 更新日志，格式同第 5 节）
git commit -am "…beta 版日志…"
git push origin beta

# 4. 打 tag 并推：tag 落在 beta 分支的提交上
git tag v3.1.0-beta.1
git push origin v3.1.0-beta.1

# 5. 跟踪本仓库的构建与发布
gh run list --repo Mr-huzhifei/Huzfapi --workflow build.yml --limit 4

# 6. 核对公开状态、预发布标记与全部附件
gh release view v3.1.0-beta.1 --repo Mr-huzhifei/Huzfapi --json isDraft,isPrerelease,assets
```

预发布验收：`isDraft` 为 `false`、`isPrerelease` 为 `true`、桌面端和服务端附件完整，正式通道不应收到预发布更新。手机产物和额外分发渠道按实际启用情况另验。

**三处不能错**，每处错了都有明确症状：

1. **六处版本号漏了后缀**（写成 `3.1.0`）：比较是按 semver 做的，运行版本 `3.1.0` 对线上 tag `3.1.0-beta.1` 会判成「当前比线上新」，**beta 用户永远收不到更新**。六个文件都接受带后缀的版本号（Cargo / npm / tauri.conf.json 都认），照 tag 抄即可。APK 的 `versionCode` 由 semver 前三段折算、不带后缀（见 `android/variables.gradle`），beta 与同号正式版取同一个值，不构成冲突。
2. **Release 漏标 pre-release**：标记就是开关的分界线，正式通道排除预发布。自动发布根据 semver 预发布后缀判定；应急脚本也会设置。若已有公开版本的标记不一致，自动流程明确失败，不擅自改写。
3. **tag 打在 `main` 上**：beta 是集成分支，beta 版要的是它的快照。打在 `main` 上要么不含 beta 分支的新改动（白测一场），要么等于把还没发布的改动提前推进 `main`。

构建仓库 `.github/workflows/docker.yml` 发布 beta 时同时产出完整版本标签（如 `3.3.0-beta.3`）与滚动 `:beta`，**不移动 `:latest`**。Docker 用户用 `${DOCKER_IMAGE}:beta` 跟随 beta，或用完整版本号固定版本；手动 dev 构建不会移动 `:beta`。

后续常见三件事：

- **再发一个 beta**：核心号不变、递增序号（`3.1.0-beta.2`，六处一起改，上面那套命令照走）。预发布序号能分出先后（`beta.2` > `beta.1`），已经在 beta 上的人照样收到更新 —— 所以 beta 之间也要保持「tag 与版本号逐字一致」。
- **转正**（发 `3.1.0` 正式版）：按第 5 节在 `main` 上走，六处版本号去掉后缀。**beta 用户不会自动接回正式版**：开关开着的人只看预发布版（`pick_listed_release` 按「当前跑的是不是 beta 版」筛），转正的 `3.1.0` 对他们不算更新 —— 要留在 beta 频道的人等下一个 beta（`3.2.0-beta.1` 一出现就收得到）；想回正式版由用户自己关开关，关掉后只在**版本号高于他手上那个 beta** 的正式版发布时才收到更新（`3.1.0` > `3.1.0-beta.1`，但更早的 `3.0.9` 不会把他降级）。
- **「打开了却没有反应」**：仓库里一个预发布 Release 都没有时，打开这个开关也只会看到正式版 —— 第一次 beta 发出去之后才有效果。

## 6.5 独立 WASM 插件发版流程（Agent2Providers / Agent2WebProviders）

独立 WASM 插件不再打进主程序安装包，也不再发布五平台原生压缩包；单包与批量构建统一在 `${HUZFAPI_PLUGIN_BUILD_REPO}` 完成（改版本、写日志与推 tag 同样适用「先问人、后推送」两条红线）：

0. **先扫描实际有改动的包并核对跨仓库依赖**：
   - 运行 `node scripts/release-plugins.mjs`（或 `npm run release:plugins`）一次巡检 `plugin/Agent2Providers`、`plugin/Agent2WebProviders`、`plugin/Agent2TaskPlugins` 与 `plugin/Agent2LocalCollectors`：对比每个子包自上次发版 tag 以来的源码改动、共享模块依赖（`wasm/sdk`、`sdk`、`*-common`、`#[path = "..."]` 跨目录引用）以及是否声明了最新主程序才支持的新宿主能力。
   - **只发有改动的包**：不要对未改动插件顺手打新包；多插件同轮发版时，每个单包提交与 `git tag` 各自写**只属于本插件**的「核心更新 / 其他更新」日志，不把无关插件内容混入。
   - **先后依赖顺序（联动必看）**：
     - 若本次网页插件用到 `Agent2Providers/wasm/sdk` 的新改动，**必须先提交并推送 `Agent2Providers` 的 `beta` 分支**，再推 `Agent2WebProviders` 的单包 tag（网页单包工作流默认按 `sdk_ref=beta` 检出上游 SDK）。
     - 若某插件 `wasm.json` 依赖本次主程序新增宿主能力（如宿主机计算或新登录能力），需确认配套主程序版本同步发布，并在更新日志及用户提示中注明所需主程序版本下限。

1. **单提供商 WASM 发版（`Agent2Providers` 与 `Agent2WebProviders` 均适用）**
   - 用 `node scripts/release-plugins.mjs bump <id>=<目标版本|next-beta|patch> ...` 同步递增目标插件 `wasm/<id>/pack.json` 与 `wasm/<id>/Cargo.toml` 版本号（beta 测试包保留 `-beta.<n>` 后缀）；脚本会自动先跑不带 `--locked` 的 `cargo check --workspace --target wasm32-unknown-unknown` 刷新 `wasm/Cargo.lock`，再跑带 `--locked` 的检查对齐 CI。
   - 逐个插件提交发布日志（`## 核心更新` / `## 其他更新`）并打轻量/附注标签 `wasm-<id>-v<version>`：触发各自 `.github/workflows/wasm-build.yml` 派发到构建仓库 `wasm-release.yml`；构建仓库核对 `provider_category`、编译 `wasm32-unknown-unknown`、打包并附加 `ed25519` 官方签名，建 Release `wasm-<id>-v<version>`，再通过 `PLUGIN_PUBLISH_SECRET` 上报 `${PUBLISH_HOST}/api/ci/plugins` 刷新 `plugins/catalog.json` / `community/*.json`。
   - **⚠️ 推送 tag 每批不得超过 3 个**：GitHub 同一次 `git push` 超过 3 个 tag 时会跳过 `on: push: tags:` 自动触发。多包发版请拆批推送，或用 `node scripts/release-plugins.mjs push-tags --yes` 自动按「先推分支、再每批最多 3 个 tag」顺序推送；若仍需手动补派发，可在对应源仓库运行 `gh workflow run wasm-build.yml -f provider=<id> -f version=<ver>`（注：手动触发要求 `wasm-build.yml` 已存在于该仓库的默认分支上 —— 目前 `Agent2Providers` 默认分支为 `main`、`Agent2WebProviders` 默认分支为 `beta`）。

2. **全量 / 批量 WASM 发版（`Agent2Providers` / `Agent2WebProviders`）**
   - 更新根目录 `pack.json`、`wasm/Cargo.toml`（及各自待发布子包）版本号并刷新 `wasm/Cargo.lock`；
   - **先后顺序**：若要同时发 `Agent2WebProviders`，**必须先在 `Agent2Providers` 推好同版本 `v<version>` tag**，`Agent2WebProviders` 的 `.github/workflows/build.yml` 会校验上游 SDK `v<version>` tag 已存在；
   - 推送 `v<version>` tag：派发至 `wasm-batch-release.yml`，产出批量汇总 Release（`v<version>` 或 `web-v<version>`）与逐包 Release（`wasm-<id>-v<version>`）并上报官网后台；若某阶段失败需要补推，可在插件构建仓库手动触发 `publish-wasm-artifacts.yml`（支持参数 `-f only=all|publish|website|mirror`）。

## 7. 本 fork 验收清单

- [ ] `npm run check:packaging` 通过，六处版本号一致，工作区没有无关改动。
- [ ] `frontend-artifacts` 与 `rust-tests` 在目标提交上通过，再进入正式发版。
- [ ] `build.yml` 的 macOS、Windows、Linux 桌面端、Linux 服务端 amd64 / arm64 和 Windows 服务端作业全部成功。
- [ ] 每个桌面包和服务端包都带同名 `.sha256`，Linux 服务端包内含 `huzfapi-server`、`ui/`、`install.sh`、`huzfapi.service` 和 `huzfapi.env.example`。
- [ ] `publish` 已下载所有 artifact，Release 中有 `Huzfapi-<版本>-manifest.md`、桌面包、服务端包和校验文件，正式版 / beta 的 `Prerelease` 状态正确。
- [ ] 安装包「关于」页版本号与 tag 一致，Linux deb / AppImage、Windows NSIS 和 macOS DMG 至少各完成一次安装或启动验证。
- [ ] Android / iOS 只有在手动运行 `mobile-packages.yml` 时才验收。Android 需要稳定签名，iOS 未签名包需要重签后才能作为可安装分发包。
- [ ] `updates/app.json` 与 GitHub Release 的版本和下载文件名一致，客户端检查更新能找到本次 Release。
- [ ] 若同时发布独立 WASM 插件，再按第 6.5 节和插件仓库的构建 / 签名 / 目录验收清单执行。
## 8. 已知坑与排查

### 8.0 多账号权限对照（本机推送 / 查进度前先核对）

本 fork 主程序的 build / release run 在 `Mr-huzhifei/Huzfapi` 自己运行，不需要 `BUILDER_DISPATCH_TOKEN`、独立主程序构建仓库或跨账号镜像。下表中 `${BUILD_REPO}` 和 `Agent2Builder` 仅适用于上游模板或已经另行配置的部署。

本机 `gh` 同时登录多个账号时，**操作本项目时使用有权访问 `Mr-huzhifei/Huzfapi` 的账号**；操作其他组织仓库时临时取用对应账号令牌，不要来回改全局默认登录态（遇到仓库 404 先查是否用错了账号）：

| 仓库 | 归属账号 / `gh auth token --user` | 常见动作 |
|---|---|---|
| `Mr-huzhifei/Huzfapi` | `Mr-huzhifei` | 推主程序分支 / tag、查看 build / release run 和 Release |
| `ProvidersPlugin/Agent2Providers`、`Agent2WebProviders`、`Agent2TaskPlugins`、`Agent2LocalCollectors` | `aimodcc` | 推插件 `beta` / `main` / tag、手动触发单包构建工作流 |
| `${HUZFAPI_PLUGIN_BUILD_REPO}` | `Agent2Builder` | 仅在独立插件发布时查看插件构建 run |

推送插件标签或核对 CDN 目录时，直接使用 `node scripts/release-plugins.mjs push-tags --yes` / `verify` 会自动绑定对应账号凭据与 GitHub 代理。

### 8.1 secrets 放在哪

**构建、签名与官网上报用的 secret 分别放在对应构建仓库（主程序 `${BUILD_REPO}` 与插件 `${HUZFAPI_PLUGIN_BUILD_REPO}`）**，各源码仓库只需保留向对应构建仓库派发事件所需的令牌。

| secret | 在哪 | 用途 | 缺了会怎样 |
|---|---|---|---|
| `HUZFAPI_PLUGIN_KEY` | 插件构建仓库 | WASM 插件包 ed25519 官方签名私钥（`keyId: official-2026`） | 产物未签名，网关安装时标黄 |
| `RELEASE_PUBLISH_SECRET` | 主程序构建仓库 | 向 `${PUBLISH_HOST}/api/ci/releases` 签名上报主程序发布并更新官网 / CDN | 官网与 CDN feed 不更新，自动更新查不到新版 |
| `PLUGIN_PUBLISH_SECRET` | 插件构建仓库 | 向 `${PUBLISH_HOST}/api/ci/plugins` 签名上报 WASM 插件与官方目录 | 官网与 CDN 插件目录不更新 |
| `ANDROID_KEYSTORE_BASE64` / `ANDROID_KEYSTORE_PASSWORD` / `ANDROID_KEY_ALIAS` / `ANDROID_KEY_PASSWORD` | `Mr-huzhifei/Huzfapi` | `mobile-packages.yml` 的 APK 签名 | Android 手动作业明确失败 |
| `IOS_CERTIFICATE_BASE64` / `IOS_CERTIFICATE_PASSWORD` / `IOS_PROVISIONING_PROFILE` / `IOS_TEAM_ID` | `Mr-huzhifei/Huzfapi`（当前未接入） | iOS 签名 | 当前 iOS 任务产出未签名 IPA，需手动重签 |
| `DOCKERHUB_USERNAME` / `DOCKERHUB_TOKEN` | 主程序构建仓库 | 推 Docker Hub | 镜像工作流明确失败 |
| `GHCR_TOKEN` | 主程序构建仓库 | 推 GHCR。**必须是 aimod-cc 账号**、仅 `write:packages` 的 classic PAT（内置 `GITHUB_TOKEN` 只认构建账号自己的命名空间，跨账号会被拒） | 镜像工作流明确失败 |
| `SOURCE_RELEASE_TOKEN` | **主程序构建仓库** | 同步主仓库 Release，限定源码仓库 Contents: write | `mirror` 明确失败，可单独重跑 |
| `BUILDER_DISPATCH_TOKEN` | 本 fork 不需要 | 主程序直接在源码仓库构建 | 不要为本 fork 配置 |

**GitHub 的 secret 值读不回来**（设计如此），所以「把 secret 从 A 仓库搬到 B 仓库」只能由人重新填一遍，不能脚本复制。迁移构建仓库时按上表逐项重配。

`BUILDER_DISPATCH_TOKEN` 需要对目标构建仓库具有触发权限（可配为对应仓库 `contents: write` 的 PAT 或授权 token）。

### 8.2 镜像与 GHCR

- **GHCR 新包默认私有**：首次推送后需到包设置手动改 Public，否则别人 `docker pull` 会 401（API 改不了这个默认值）。
- **镜像名不能用 `${GITHUB_REPOSITORY}`**：工作流跑在构建仓库里，那个变量会解析成构建仓库的名字，镜像就推到构建账号的命名空间下去了。`docker.yml` 用 `GHCR_OWNER` / `GHCR_IMAGE` 两个 env 显式指定，换主仓库时连同 `SOURCE_URL`（`org.opencontainers.image.source` 的覆盖值）一起改这三处。
- **包要关联主仓库**：`metadata-action` 默认把 `org.opencontainers.image.source` 填成「工作流所在仓库」（= 构建仓库），跨账号连不上。`docker.yml` 在 `labels:` 里显式重写为主仓库地址，这样 GHCR 的包页面才会指回 `Mr-huzhifei/Huzfapi`。

### 8.3 代理

- **gh 不读 git 的代理配置，跑 gh 前要先设代理环境变量**：`gh` 是 Go 程序，不读 `~/.gitconfig` 里的 `http(s).proxy`，也不读 Windows 系统代理（WinINET），只认 `HTTPS_PROXY` / `HTTP_PROXY` 环境变量。本机 GitHub 直连时通时不通，手动执行 gh 命令前先设：

  ```bash
  export HTTPS_PROXY=$(git config --get-urlmatch http.proxy https://github.com || git config --get https.proxy)
  ```

  只设 `HTTPS_PROXY` 就够（gh 的请求全是 HTTPS，实测不读 `HTTP_PROXY`）。`scripts/release.sh` 已内置这一步（从 git 配置读取后透传给 gh），用脚本发版无需手动设。代理没开时 gh 会立刻报 `proxyconnect tcp: ... connection refused` 而不回退直连 —— 与 `git push` 的表现一致。

### 8.4 重配 Android 签名（本 fork）

- **APK 签名走四个 secret，缺一个 Android 手动作业直接红**。密钥本体（`*.jks`）与 `keystore.properties` 都在 `.gitignore` 里，只在打包机与 `Mr-huzhifei/Huzfapi` secret 各存一份。来源是打包机 `desktop-tauri/mobile/android/` 下的 `huzfapi-release.jks` 与 `keystore.properties`，keyAlias 以实际签名密钥为准。
- 重配 / 补配的操作（在打包机上执行，值从本地文件读，不要手抄）：

  ```bash
  cd desktop-tauri/mobile/android
  # base64 必须是单行（-w0），带换行会解出损坏的 jks
  base64 -w0 huzfapi-release.jks > /tmp/ks.b64
  gh secret set ANDROID_KEYSTORE_BASE64 --repo Mr-huzhifei/Huzfapi < /tmp/ks.b64
  # 其余三个直接取 keystore.properties 的值，去掉键名与换行
  sed -n 's/^storePassword=//p' keystore.properties | tr -d '\n' | gh secret set ANDROID_KEYSTORE_PASSWORD --repo Mr-huzhifei/Huzfapi
  sed -n 's/^keyAlias=//p'      keystore.properties | tr -d '\n' | gh secret set ANDROID_KEY_ALIAS --repo Mr-huzhifei/Huzfapi
  sed -n 's/^keyPassword=//p'   keystore.properties | tr -d '\n' | gh secret set ANDROID_KEY_PASSWORD --repo Mr-huzhifei/Huzfapi
  rm -f /tmp/ks.b64
  gh secret list --repo Mr-huzhifei/Huzfapi   # 只显示名字与更新时间，值读不回来
  ```

  校验密钥本身是否可用：`keytool -list -keystore huzfapi-release.jks -storepass <storePassword>`，应看到与 `keyAlias` 一致的别名 的 `PrivateKeyEntry`。**换密钥的后果**是已安装用户无法覆盖升级（签名不一致），不是重装一遍就好 —— 原密钥丢了等于断了 APK 的升级路径。

### 8.5 其它

- **APK 构建环境**：`mobile-packages.yml` 清除本机 Java 绝对路径，将 Gradle 镜像替换为官方源，在 `android/` 中构建并用 `apksigner` 验证。
- **APK 命名**：`Huzfapi-<版本>.apk` 取自 `mobile/package.json`。手动任务保留 APK 和校验文件，不会自动挂载到 Release。
- **推含工作流改动的提交会被拒**：报错 `refusing to allow an OAuth App to create or update workflow ... without workflow scope`。解决：`gh auth switch --user <账号>` 切到目标账号，再 `gh auth refresh --scopes workflow` 授权一次。注意 `gh auth refresh` **没有 `--user` 参数**，它只作用于当前活动账号；不先 switch 就会出现「浏览器里授权的是 A，refresh 的是 B」的报错。
- **一次推超过 3 个 tag 不会全部触发构建**：GitHub 规定单次 `git push` 携带超过 3 个标签时会跳过 `on: push: tags:` 自动工作流。批量发多个单包插件时按 ≤ 3 个分批推（或使用 `scripts/release-plugins.mjs push-tags --yes`）。
- **切勿用 `git add .` 把本机工具目录带入提交**：若根目录存在 `.antigravitycli/` 等工具/IDE 运行目录或本地链接，提交前用 `git status --short` 核对并显式 `git add` 源码目录，或使用 `scripts/prepare-release.mjs` 先做干净检查。
- **单包插件版本变动后必须刷新 `wasm/Cargo.lock`**：只改 `wasm/<id>/Cargo.toml` 而不刷新锁文件会让 CI 的 `--locked` 检查直接失败；先跑不带 `--locked` 的 `cargo check --workspace --target wasm32-unknown-unknown` 再跑 `--locked`（`scripts/release-plugins.mjs bump` 已内置这两步）。
- **协议库随仓库构建**。`desktop-tauri/src-tauri/provider-protocol` 为本地依赖，上游版本见其 README。更新时同步检查插件导入名、签名消息、Cargo.lock 与 Docker 构建上下文。
