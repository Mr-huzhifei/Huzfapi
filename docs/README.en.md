<div align="center">

# Huzfapi

**An AI routing gateway with Agent client takeover, unifying model APIs and local client configuration**

**English** | [简体中文](./README.zh-CN.md) | [繁體中文](./README.zh-Hant.md) | [日本語](./README.ja.md) | [한국어](./README.ko.md) | [Português (BR)](./README.pt-BR.md)

[![license](https://img.shields.io/badge/license-AGPL--3.0-green)](../LICENSE)
[![release](https://img.shields.io/github/v/release/Mr-huzhifei/Huzfapi?include_prereleases)](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)
[![Docker](https://img.shields.io/badge/Docker-build%20locally-2496ED)](https://github.com/Mr-huzhifei/Huzfapi/blob/main/Dockerfile)
[![stars](https://img.shields.io/github/stars/Mr-huzhifei/Huzfapi?style=flat&color=yellow)](https://github.com/Mr-huzhifei/Huzfapi/stargazers)
[![platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Docker-blue)](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)

[✨ Key Features](#-key-features) • [💬 Community & Support](#-community--support) • [🚀 Quick Start](#-quick-start) • [📦 Installation & deployment](./install.en.md) • [🧩 Plugin Development](./plugin-development.md) • [📸 Walkthrough & Screenshots](#-walkthrough--screenshots) • [🔧 Development & Build](#-development--build) • [📜 Usage Notice](#-usage-notice)

</div>

---

Huzfapi is an **AI routing gateway with Agent client takeover**. It exposes a unified model API for custom AI providers and centralizes account routing, model mapping, gateway keys and request reports. It also manages local Agent clients' connection profiles, including importing, switching and previewing configuration changes.

## ✨ Key Features

- 🔌 **Unified model APIs** — OpenAI Chat / Responses / Images and Anthropic Messages, with a unified model catalog; Raccoon, Loomy, ModelScope, WorkBuddy and Doubao Work supply image generation, while Raccoon, Loomy, ModelScope and WorkBuddy also support reference-image editing. Both are available as AI assistant tools
- 🧭 **AI routing** — model mapping, account priority, load balancing, session affinity and failover in one place
- 🤖 **Agent client takeover** — manage multiple connection profiles for local clients, import existing settings, preview writes and switch between the gateway and custom services
- 🧩 **Plugin extensions** — install and update additional providers, scheduled tasks and usage collectors on demand as standalone plugins, with regions and quota pools kept isolated; sensitive actions such as local credential access or automated tasks require explicit permission
- 🧰 **Web tool emulation** — a built-in gateway adapter layer provides standard-protocol tool calling and result round-trips for supported web models, enabled by default and toggleable on demand
- 🛡️ **Egress proxies** — select proxy-pool exits for accounts and update tasks
- 🔑 **Gateway security** — scoped gateway keys, optional human verification for panel sign-in, and model requests refused by default until a key is configured
- 📊 **Request reports** — request volume, success rate, token usage, cache hit rate and a 365-day heatmap
- ⏰ **Background maintenance** — model catalog refresh, credential maintenance and software update checks; daily check-in runs per provider on that provider's own window (Qoder 10:01, ZCode 19:01, others follow the schedule time), plus a catch-up round that only touches accounts not yet checked in; additional provider-specific tasks are supplied by plugins
- 🖥️ **Three deployment forms** — Windows / macOS / Linux desktop apps, headless Windows / Linux servers and Docker (amd64 / arm64); no Node runtime required, with a six-language interface

## ❤️ Sponsors

Thanks to Beichen API, IPWO and ProxyLane for sponsoring this project.

<table>
<tr>
<td width="180" align="center"><a href="https://beichenapi.com/register?aff=QWJJYF7PT8SY"><img src="../desktop-tauri/ui/assets/providers/beichen.png" alt="Beichen API" width="64" /><br /><strong>Beichen API</strong></a></td>
<td><strong>One API for multiple leading model providers.</strong><br />Beichen offers an OpenAI-compatible AI API relay with streaming responses and connection support for long-reasoning models. Select the first card in Huzfapi's Add account → API templates, then enter your own API key alongside the prefilled endpoint.<br /><br /><a href="https://beichenapi.com/register?aff=QWJJYF7PT8SY"><strong>Register / Get an API key ↗</strong></a></td>
</tr>
<tr>
<td width="180" align="center"><a href="https://www.ipwo.net/?code=LQW28BAYK"><img src="../desktop-tauri/ui/assets/sponsors/ipwo.png" alt="IPWO" width="140" /><br /><strong>IPWO Residential IPs</strong></a></td>
<td><strong>Rotating, static and unlimited residential proxy plans.</strong><br />IPWO offers residential IPs across multiple regions, with country- and city-level targeting and HTTP(S) / SOCKS5 support. Add the proxy address in Huzfapi's Network proxy page for use by accounts and service routes.<br /><br /><a href="https://www.ipwo.net/?code=LQW28BAYK"><strong>Explore plans / Get residential IPs ↗</strong></a></td>
</tr>
<tr>
<td width="180" align="center"><a href="https://proxylane.dev/zh-cn/isp-proxies"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/proxylane-logo-for-dark-bg.png" /><img src="../assets/proxylane-logo-for-light-bg.png" alt="ProxyLane" width="140" /></picture><br /><strong>ProxyLane Static ISP</strong></a></td>
<td><strong>Dedicated native static residential ISP proxies for AI accounts.</strong><br />IPs come from real home broadband operators with low Scamalytics fraud scores, and each IP is dedicated to you with unlimited traffic starting from $3.90. Add one exit per account on Huzfapi's Network proxy page.<br /><br /><a href="https://proxylane.dev/zh-cn/isp-proxies"><strong>Explore plans / Get static IPs ↗</strong></a></td>
</tr>
</table>

## 💬 Community & Support

- **💖 Donate**: if Huzfapi helps you, you are welcome to [buy the author a coffee](./SPONSOR.md); donations are voluntary and unlock nothing.
- **🤝 Sponsorship / business**: want to sponsor the project, or feature your product here? Email [539899265@qq.com](mailto:539899265@qq.com).

## 🚀 Quick start

Three forms — pick the one that matches your setup; **the complete install, upgrade, uninstall and troubleshooting guide is in [Installation & deployment](./install.en.md)**.

| Form | Artifact | Interface |
| --- | --- | --- |
| **Desktop** (Windows / macOS / Linux) | `Huzfapi_<version>_x64-setup.exe`, `_universal.dmg`, `_amd64.deb`, `_amd64.AppImage` | App window |
| **Server** (Windows Server / Linux, headless) | `huzfapi-server-windows-amd64.zip`, `huzfapi-server-linux-<arch>.tar.gz` | Browser panel |
| **Docker** | `huzfapi:local` (amd64 / arm64) | Browser panel |

**Desktop**: add a custom provider and account, create a gateway key, then apply a connection profile on the Agent page or configure your client with `http://127.0.0.1:3065/v1` and that key. Additional provider capabilities require the corresponding plugin.

**Server** (no GUI; registered as a system service and started at boot):

```bash
# Linux
tar -xzf huzfapi-server-linux-amd64.tar.gz && cd huzfapi-server-linux-amd64 && sudo bash install.sh
```

```powershell
# Windows Server (administrator PowerShell)
Expand-Archive huzfapi-server-windows-amd64.zip -DestinationPath C:\huzfapi-pkg
cd C:\huzfapi-pkg; .\install-service.ps1
```

**Docker**:

```bash
git clone https://github.com/Mr-huzhifei/Huzfapi.git
cd Huzfapi
docker compose up -d --build
```

Whichever form you pick, open the panel afterwards (`http://127.0.0.1:3065/`; use the host IP for the server and Docker forms). On first start a default administrator `huzf` / `huzf` is created automatically (it can also be preset with environment variables); change the password immediately under "Settings → Account", then create a key on the "Gateway Keys" page. Connectivity check: `curl http://127.0.0.1:3065/health`

**Mobile**: open `http://<gateway IP>:3065/m` in a browser (you can "Add to Home Screen" for a full-screen PWA). For a standalone icon, install `Huzfapi-<version>.apk` (Android) or `Huzfapi-<version>.ipa` (iOS, unsigned — re-sign it yourself) from the Release. Details: [Install & deploy → Mobile](./install.en.md#mobile).

## 📸 Walkthrough & Screenshots

> Follow these 6 annotated steps to go from first launch to a connected AI client. All screenshots adapt automatically to GitHub's light/dark theme; full documentation is also built into the app's **Docs** page.

### 1. Install Plugins

Open **Plugins**, browse by category, search for the service you need, and click **Install**:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/plugins-catalog-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/plugins-catalog-light.webp" alt="Plugins catalog: browse categories, search providers, and install with one click" />
</picture>

### 2. Add & Manage Accounts

Click **Add account** to sign in with an installed plugin provider or pick a built-in API template / custom provider:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/accounts-add-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/accounts-add-light.webp" alt="Add account: switch between plugin providers, API templates, and custom endpoints" />
</picture>

Manage your multi-account pool, bind independent outbound proxies, toggle accounts, and monitor credit balances:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/accounts-list-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/accounts-list-light.webp" alt="Accounts management: per-account proxy, rate-limit cooldown, expiry, and balance" />
</picture>

### 3. Fetch & Configure Models

Filter models by provider, fetch the latest upstream catalog, toggle model availability, and assign external aliases:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/models-list-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/models-list-light.webp" alt="Model management: filter by provider, refresh catalog, toggle models, and map aliases" />
</picture>

### 4. Routing & Model Groups

Create virtual model groups, drag provider cards to order priority and failover, configure sticky sessions, and verify decisions in **Request Replay**:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/routing-config-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/routing-config-light.webp" alt="Routing configuration: virtual model groups, drag-to-order provider priority, and sticky sessions" />
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/routing-replay-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/routing-replay-light.webp" alt="Request Replay: inspect rule matching, 429 failover traces, and final serving accounts" />
</picture>

### 5. Create Gateway API Keys

Issue dedicated keys for each client or teammate with provider/model allowlists, concurrency caps, and token or request limits:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/keys-create-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/keys-create-light.webp" alt="Gateway API Key configuration: scope allowed providers/models and set usage quotas" />
</picture>

### 6. One-Click Agent Client Setup

Pick a detected local client (Claude Code, Codex, OpenCode, VS Code Copilot, etc.), bind a Gateway Key, choose models, and preview changes before writing:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/clients-agent-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/clients-agent-light.webp" alt="Agent Setup: auto-detect local AI clients, bind Gateway Key, and apply configs with backup" />
</picture>

### Report

Overview: requests / success rate / tokens / top model, with account and provider rankings, usage donuts and a 365-day activity heatmap:

![Report overview: stat cards, top accounts / providers, model and provider usage donuts](../assets/screenshots/report-overview.png)

Trends: 24-hour **cache hit rate** (line) and **token consumption** (area) on twin axes, with a per-day token bar chart below:

![Report trends: dual-axis cache hit rate and token consumption, per-day token bars](../assets/screenshots/report-trends.png)

## 🔧 Development & Build

### Requirements

- Rust >= 1.77 and the Tauri 2 toolchain (to compile the desktop app itself; Windows also needs the WebView2 runtime)
- Node.js >= 18.17 (only to run `npm run tauri:*` and frontend build scripts; the desktop app does not depend on Node at runtime)
- Target platforms: Windows / macOS / Linux desktops, headless Windows / Linux servers, and a Docker server

### Common scripts

```bash
npm run tauri:install      # Install desktop dependencies (same as npm --prefix desktop-tauri install)
npm run tauri:dev          # Launch the desktop app in dev mode (with hot reload)
npm run tauri:build        # Build the desktop installer

npm run build:icon         # Generate the icon source image (run after changing the icon design, then run tauri icon)
```

The build artifact is `target/release/bundle/nsis/Huzfapi_<version>_x64-setup.exe` (about 8.6 MB as of 3.0; `src-tauri/.cargo/config.toml` points cargo's `target-dir` at the project root's `target/`).

The macOS `.dmg` **can only be built on macOS** (`npm --prefix desktop-tauri run build -- --target universal-apple-darwin`) — it cannot be cross-compiled from Windows, so the official artifact comes from the CI `build` workflow (`macos-latest`, two targets merged). Docker images and the server archives used for in-container updates come from the same workflow's `linux-server` job, which reuses the Dockerfile's compile path so the executable inside is built from the same toolchain as the image.

## 📜 Usage Notice

### Credential and data security

Account credentials are encrypted in the local database, but exports, backups and key files may still contain sensitive data. Keep them private; do not upload them to public repositories or cloud storage, or share them with others.

### No warranty

The project is provided "as is", without guarantees of availability, stability, security or suitability for a particular purpose. Trademarks and services belong to their respective owners. The complete license and warranty terms are in [LICENSE](../LICENSE).

## 📄 License

This project uses the same [GNU Affero General Public License v3.0 (AGPL-3.0)](../LICENSE) as the provider plugin repository. Use, modification and distribution, including commercial use, are permitted under the license. Preserve copyright and license notices and fulfill applicable source-code obligations. If you offer a modified version over a network, you must offer its Corresponding Source to those users.

## ⭐ Star History

<a href="https://star-history.com/#Mr-huzhifei/Huzfapi&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date" />
  </picture>
</a>

<div align="center">

**[Download the latest release](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)** • **[Report an issue](https://github.com/Mr-huzhifei/Huzfapi/issues)**

If this project helps you, a ⭐️ Star is appreciated!

</div>
