<div align="center">

# Huzfapi

**AI 라우팅 게이트웨이 + Agent 클라이언트 설정 관리로 모델 API와 로컬 설정을 통합**

[English](./README.en.md) | [简体中文](./README.zh-CN.md) | [繁體中文](./README.zh-Hant.md) | [日本語](./README.ja.md) | **한국어** | [Português (BR)](./README.pt-BR.md)

[![license](https://img.shields.io/badge/license-AGPL--3.0-green)](../LICENSE)
[![release](https://img.shields.io/github/v/release/Mr-huzhifei/Huzfapi?include_prereleases)](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)
[![Docker](https://img.shields.io/badge/Docker-Compose-2496ED)](./install.ko.md#docker)
[![배포 테스트](https://github.com/Mr-huzhifei/Huzfapi/actions/workflows/deploy-smoke.yml/badge.svg?branch=main)](https://github.com/Mr-huzhifei/Huzfapi/actions/workflows/deploy-smoke.yml?query=branch%3Amain)
[![stars](https://img.shields.io/github/stars/Mr-huzhifei/Huzfapi?style=flat&color=yellow)](https://github.com/Mr-huzhifei/Huzfapi/stargazers)
[![platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Docker-blue)](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)

[🚀 빠른 시작](#-빠른-시작) • [📦 설치와 배포](./install.ko.md) • [✨ 핵심 기능](#-핵심-기능) • [💬 커뮤니티 및 지원](#-커뮤니티-및-지원) • [📸 사용 매뉴얼 & 화면 미리보기](#-사용-매뉴얼--화면-미리보기) • [🔧 개발 및 빌드](#-개발-및-빌드) • [📜 사용 고지](#-사용-고지)

</div>

---

Huzfapi는 **AI 라우팅 게이트웨이와 Agent 클라이언트 설정 관리** 프로젝트입니다. 사용자 지정 AI 공급자를 통합 모델 API에 연결하고 계정 라우팅, 모델 매핑, 게이트웨이 키와 요청 리포트를 한곳에서 관리합니다. 로컬 Agent 클라이언트의 연결 프로필 가져오기, 전환, 쓰기 미리보기도 지원합니다.

## 🚀 빠른 시작

**Linux 한 줄 설치**

AMD64 또는 ARM64 서버에서 root 권한으로 Bash를 열고 **명령 하나만** 실행하세요. 모든 방식에 `curl`이 필요합니다. Baota와 Docker에는 Git과 Docker Compose도 필요합니다.

| 배포 방식 | 설치 명령 |
| --- | --- |
| **Baota 패널** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install.sh)` |
| **Linux 기본 설치(systemd)** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install-linux.sh)` |
| **Docker 직접 연결** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install-docker.sh)` |
| **Docker + Caddy(HTTPS)** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install-proxy.sh) --domain api.example.com` |

Caddy를 사용하려면 `api.example.com`을 서버를 가리키는 도메인으로 바꾸고 80번과 443번 포트를 비워 두세요. Baota에서 이미 Nginx를 사용 중이면 첫 번째 행을 선택하세요.

처음 설치할 때 터미널에 표시된 관리자 암호를 저장하고 로그인 후 즉시 변경하세요. 직접 연결할 때는 `http://서버IP:3065/`, Caddy를 사용할 때는 `https://내도메인/`을 여세요.

| 기타 플랫폼 | 다운로드 및 접속 |
| --- | --- |
| **데스크톱** | [Windows, macOS 또는 Linux용 설치 파일 다운로드](https://github.com/Mr-huzhifei/Huzfapi/releases/latest) |
| **Windows Server** | [`huzfapi-server-windows-amd64.zip`](https://github.com/Mr-huzhifei/Huzfapi/releases/latest/download/huzfapi-server-windows-amd64.zip) |
| **모바일** | 패널 주소 뒤에 `/m`을 붙여 모바일 브라우저에서 여세요. |

**[설치, 업그레이드 및 문제 해결 안내](./install.ko.md) →**

## ✨ 핵심 기능

- 🔌 **통합 모델 API** — OpenAI Chat / Responses / Images, Anthropic Messages 및 통합 모델 목록. Raccoon, Loomy, ModelScope, WorkBuddy, Doubao Work가 이미지 생성을 제공하며 Raccoon, Loomy, ModelScope, WorkBuddy는 참조 이미지 편집도 지원. 생성과 편집은 AI 어시스턴트 도구로도 사용 가능
- 🧭 **AI 라우팅** — 모델 매핑, 계정 우선순위, 부하 분산, 세션 고정 및 장애 전환
- 🤖 **Agent 클라이언트 설정 관리** — 여러 연결 프로필, 기존 설정 가져오기, 쓰기 미리보기 및 서비스 전환
- 🧩 **플러그인 확장** — 추가 공급자, 예약 작업, 사용량 수집 기능을 독립 플러그인으로 필요에 따라 설치·업데이트하며 지역과 사용량 풀을 분리합니다. 로컬 자격 증명 읽기나 자동화 작업 등 민감한 동작은 명시적 권한이 필요합니다
- 🧰 **웹 도구 모의 호출** — 게이트웨이 내장 통합 어댑터 계층을 통해 지원되는 웹 모델에 표준 프로토콜 호환 도구 호출과 결과 반환을 제공합니다. 기본으로 활성화되어 있으며 필요에 따라 끌 수 있습니다
- 🛡️ **아웃바운드 프록시** — 계정과 업데이트 작업에 프록시 풀의 출구 선택
- 🔑 **게이트웨이 보안** — 권한별 키, 패널 로그인 사람 확인, 키 미설정 시 모델 요청 기본 거부
- 📊 **요청 리포트** — 요청 수, 성공률, 토큰 사용량, 캐시 적중률, 365일 히트맵
- ⏰ **백그라운드 관리** — 모델 목록, 자격 증명 및 소프트웨어 업데이트 확인. 매일 체크인은 각 공급자의 자체 접수 시작 시각에 실행되고(Qoder 10:01, ZCode 19:01, 나머지는 일정 시각), 아직 체크인하지 않은 계정만 대상으로 하는 보충 실행도 있습니다. 추가 공급자별 작업은 플러그인이 제공
- 🖥️ **세 가지 실행 방식** — Windows / macOS / Linux 데스크톱, Windows / Linux 헤드리스 서버, Docker(amd64 / arm64). Node 런타임 불필요, UI 6개 언어

## ❤️ 스폰서

본 프로젝트를 후원하는 Beichen API, IPWO, ProxyLane 세 스폰서에 감사드립니다.

<table>
<tr>
<td width="180" align="center"><a href="https://beichenapi.com/register?aff=QWJJYF7PT8SY"><img src="../desktop-tauri/ui/assets/providers/beichen.png" alt="Beichen API" width="64" /><br /><strong>Beichen API</strong></a></td>
<td><strong>하나의 API로 여러 주요 모델을 연결합니다.</strong><br />Beichen은 OpenAI 호환 AI API 중계 서비스를 제공하며 스트리밍 응답과 장시간 추론 모델의 연결을 지원합니다. Huzfapi의 "계정 추가 → API 템플릿"에서 첫 번째 카드를 선택하면 접속 주소가 자동 입력되므로, 본인의 API Key를 입력하면 됩니다.<br /><br /><a href="https://beichenapi.com/register?aff=QWJJYF7PT8SY"><strong>가입 / API Key 받기 ↗</strong></a></td>
</tr>
<tr>
<td width="180" align="center"><a href="https://www.ipwo.net/?code=LQW28BAYK"><img src="../desktop-tauri/ui/assets/sponsors/ipwo.png" alt="IPWO" width="140" /><br /><strong>IPWO 주거용 IP</strong></a></td>
<td><strong>동적·고정·무제한 주거용 프록시를 용도에 맞게 선택하세요.</strong><br />IPWO는 여러 지역의 주거용 IP를 제공하며 국가·도시 단위 지정과 HTTP(S) / SOCKS5를 지원합니다. 받은 프록시 주소를 Huzfapi의 "네트워크 프록시"에 추가하면 계정과 서비스 연결 경로에 사용할 수 있습니다.<br /><br /><a href="https://www.ipwo.net/?code=LQW28BAYK"><strong>요금제 보기 / 주거용 IP 받기 ↗</strong></a></td>
</tr>
<tr>
<td width="180" align="center"><a href="https://proxylane.dev/zh-cn/isp-proxies"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/proxylane-logo-for-dark-bg.png" /><img src="../assets/proxylane-logo-for-light-bg.png" alt="ProxyLane" width="140" /></picture><br /><strong>ProxyLane 정적 주거용 IP</strong></a></td>
<td><strong>AI 계정 전용 네이티브 정적 주거용 ISP 프록시.</strong><br />실제 가정용 브로드밴드 사업자의 IP를 사용하며 Scamalytics 사기 점수가 낮고, IP마다 단독 할당되며 트래픽 무제한으로 $3.90부터 이용할 수 있습니다. Huzfapi의 "네트워크 프록시" 페이지에서 계정마다 출구 하나를 지정하면 됩니다.<br /><br /><a href="https://proxylane.dev/zh-cn/isp-proxies"><strong>요금제 보기 / 정적 주거용 IP 받기 ↗</strong></a></td>
</tr>
</table>

## 💬 커뮤니티 및 지원

- **💖 후원**: Huzfapi가 도움이 되셨다면 [작성자에게 커피 한 잔](./SPONSOR.md)도 환영합니다. 후원은 자발적이며 아무 기능도 해제되지 않습니다.
- **🤝 스폰서 / 비즈니스**: 프로젝트를 후원하거나 여기에 제품을 소개하고 싶다면 [539899265@qq.com](mailto:539899265@qq.com)으로 메일 주세요.

## 📸 사용 매뉴얼 & 화면 미리보기

> 아래 6단계 주석 가이드를 따라 플러그인 설치부터 로컬 AI 클라이언트 연결까지 빠르게 설정할 수 있습니다. 모든 스크린샷은 GitHub 라이트/다크 테마에 자동 대응하며, 전체 문서는 앱 내 **문서** 페이지에서도 확인할 수 있습니다.

### 1. 플러그인 설치

왼쪽 **Plugins** 메뉴에서 유형별로 탐색하거나 검색한 뒤 **Install**을 클릭합니다:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/plugins-catalog-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/plugins-catalog-light.webp" alt="플러그인 카탈로그: 유형별 탐색, 검색 및 원클릭 설치" />
</picture>

### 2. 계정 추가 및 관리

**Add account**를 눌러 플러그인 제공자 로그인 또는 내장 API 템플릿 / 커스텀 제공자를 추가합니다:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/accounts-add-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/accounts-add-light.webp" alt="계정 추가: 플러그인 제공자, API 템플릿, 커스텀 엔드포인트 전환" />
</picture>

다중 계정 풀에서 계정별 프록시 연결, 활성/비활성 전환, 429 쿨다운 및 잔액을 한눈에 관리합니다:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/accounts-list-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/accounts-list-light.webp" alt="계정 관리: 개별 프록시, 쿨다운, 만료일 및 잔액 확인" />
</picture>

### 3. 모델 가져오기 및 설정

공급자별 필터링, 업스트림 모델 목록 새로고침, 노출 토글 및 별칭 매핑을 구성합니다:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/models-list-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/models-list-light.webp" alt="모델 관리: 공급자별 필터, 모델 새로고침, 활성 전환 및 별칭 매핑" />
</picture>

### 4. 라우팅 및 가상 모델 그룹

가상 모델 그룹을 만들고 카드를 드래그해 우선순위와 세션 고정을 구성하며, **Request Replay**에서 429 자동 전환 경로를 검증합니다:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/routing-config-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/routing-config-light.webp" alt="라우팅 구성: 가상 모델 그룹, 드래그 우선순위 정렬 및 세션 고정" />
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/routing-replay-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/routing-replay-light.webp" alt="요청 리플레이: 일치 규칙, 429 장애 조치 추적 및 최종 처리 계정 확인" />
</picture>

### 5. 게이트웨이 API 키 생성

클라이언트나 팀원별로 전용 키를 발급하고 허용 공급자/모델, 동시 요청 수, 토큰/횟수 한도를 설정합니다:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/keys-create-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/keys-create-light.webp" alt="게이트웨이 API 키 구성: 허용 공급자/모델 범위 및 사용량 한도 설정" />
</picture>

### 6. 원클릭 Agent 클라이언트 연결

자동 감지된 로컬 클라이언트(Claude Code, Codex, OpenCode, VS Code Copilot 등)를 선택해 게이트웨이 키와 모델을 지정하고 변경 사항을 미리 본 뒤 적용합니다:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/clients-agent-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/clients-agent-light.webp" alt="Agent 설정: 감지된 로컬 클라이언트 선택, 키 연결 및 백업 기반 적용" />
</picture>

### 리포트

개요: 요청 수 / 성공률 / 토큰 / 상위 모델과 계정·프로바이더 순위, 사용량 도넛과 365일 활동 히트맵:

![리포트 개요: 통계 카드, 상위 계정 / 프로바이더, 모델별·프로바이더별 도넛](../assets/screenshots/report-overview.png)

추세: 24시간 **캐시 적중률**(선)과 **토큰 소비**(면)를 이중 축으로 겹쳐 표시, 아래에 일별 토큰 막대 차트:

![리포트 추세: 캐시 적중률과 토큰 소비 이중 축 추세, 일별 토큰 막대 차트](../assets/screenshots/report-trends.png)

## 🔧 개발 및 빌드

### 요구 사항

- Rust >= 1.77 와 Tauri 2 도구 체인(데스크톱 앱 본체 컴파일용. Windows 에서는 WebView2 런타임도 필요)
- Node.js >= 18.17(`npm run tauri:*` 과 프런트엔드 빌드 스크립트 실행용. 데스크톱 앱은 실행 시 Node 에 의존하지 않습니다)
- 대상 플랫폼: Windows / macOS / Linux 데스크톱(플랫폼별 bundle: Windows NSIS, macOS app+dmg, Linux deb+AppImage)과 Docker 서버

### 자주 쓰는 스크립트

```bash
npm run tauri:install      # 데스크톱 의존성 설치(npm --prefix desktop-tauri install 과 동일)
npm run tauri:dev          # 개발 모드로 데스크톱 앱 실행(핫 리로드 포함)
npm run tauri:build        # 데스크톱 설치 프로그램 빌드

npm run build:icon         # 아이콘 소스 이미지 생성(아이콘 디자인을 바꾼 뒤 실행하고, 이어서 tauri icon 실행)
```

패키징 산출물은 `target/release/bundle/nsis/Huzfapi_<버전>_x64-setup.exe`(`src-tauri/.cargo/config.toml` 이 cargo 의 `target-dir` 을 프로젝트 루트의 `target/` 으로 지정합니다).

macOS 의 `.dmg` 는 **macOS 에서만 빌드할 수 있습니다**(`npm --prefix desktop-tauri run build -- --target universal-apple-darwin`). Windows 에서 크로스 컴파일할 수 없어 공식 산출물은 CI 의 `build` 워크플로(macos-latest 에서 두 타깃을 병합)가 만듭니다. Linux 데스크톱 패키지는 같은 워크플로의 `linux-desktop` job 이 만들고(deb + AppImage), Docker 이미지와 컨테이너 내 업데이트에 쓰는 서버 패키지는 `linux-server` job 이 만듭니다. 후자는 Dockerfile 의 컴파일 경로를 재사용하므로 패키지 안의 실행 파일이 이미지와 동일한 도구 체인의 산출물입니다.

## 📜 사용 고지

### 자격 증명과 데이터 보안

자격 증명은 로컬 데이터베이스에 암호화하여 저장하지만 내보내기, 백업 및 키 파일에는 민감한 데이터가 포함될 수 있습니다. 공개 저장소나 클라우드에 업로드하거나 타인과 공유하지 마세요.

### 무보증

프로젝트는 "있는 그대로" 제공하며 가용성, 안정성, 보안성이나 특정 목적 적합성을 보증하지 않습니다. 상표와 서비스의 권리는 각 소유자에게 있습니다. 전체 조건은 [LICENSE](../LICENSE)를 참고하세요.

## 📄 라이선스

플러그인 저장소와 동일한 [GNU Affero General Public License v3.0(AGPL-3.0)](../LICENSE)을 사용합니다. 상업적 이용을 포함한 사용·수정·배포가 가능하며 저작권 및 라이선스 고지와 해당 소스 제공 의무를 지켜야 합니다. 수정 버전을 네트워크 서비스로 제공할 때 해당 사용자에게 그 버전의 대응 소스를 제공해야 합니다.

## ⭐ Star History

<a href="https://star-history.com/#Mr-huzhifei/Huzfapi&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date" />
  </picture>
</a>

<div align="center">

**[최신 버전 내려받기](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)** • **[문제 보고](https://github.com/Mr-huzhifei/Huzfapi/issues)**

이 프로젝트가 도움이 되었다면 ⭐️ Star 를 눌러 주세요!

</div>
