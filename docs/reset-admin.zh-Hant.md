# 重設面板管理員（忘記密碼）

[简体中文](./reset-admin.md) | [English](./reset-admin.en.md) | **繁體中文** | [日本語](./reset-admin.ja.md) | [한국어](./reset-admin.ko.md) | [Português (BR)](./reset-admin.pt-BR.md)

本頁處理一種情況：**忘記面板的管理員密碼，進不去介面**。

密碼只以 bcrypt 雜湊存在資料庫裡，無法「找回」——只能把管理員記錄**刪掉**，
讓面板回到「未註冊」狀態，再重新播種一個（全新部署的預設管理員為 `huzf` / `huzf`；
刪除記錄後若未設定環境變數，重新啟動時會重新播種這組預設憑據）。這個操作會清空管理員帳號與密碼，
但不影響帳號池、閘道 Key、日誌與其他所有業務資料。

> 如果你還能登入，請不要用本頁的辦法：到 **設定 → 帳戶 → 修改密碼**，
> 那裡需要輸入舊密碼，改完會自動撤銷其他裝置上的登入。

## 一、先停掉程式

刪除記錄必須在程式**完全停止**時做。資料庫以 WAL 模式執行，行程還在跑的時候
寫入可能被它覆蓋，或者被鎖住。

| 形態 | 停止方式 |
| --- | --- |
| Windows 桌面端 | 托盤圖示右鍵 → **結束**（只關視窗不夠：預設是關到托盤，行程還在） |
| macOS / Linux 桌面端 | 托盤 / 選單列圖示 → **結束**（macOS 也可 `Cmd+Q` 之後確認托盤圖示已消失） |
| Windows 服務端 | 管理員 PowerShell：`Stop-Service Huzfapi` |
| Linux 服務端 | `sudo systemctl stop huzfapi` |
| Docker | 在 compose 目錄執行 `docker compose stop` |

## 二、找到資料庫檔案

資料庫是一個 SQLite 檔案 `huzfapi.db`，位於「設定目錄」下：

| 形態 | 路徑 |
| --- | --- |
| Windows（桌面端 / 服務端） | `%USERPROFILE%\.huzfapi\huzfapi.db` |
| macOS / Linux（桌面端 / 服務端） | `~/.huzfapi/huzfapi.db` |
| Docker（compose 預設） | 主機上的 `./data/huzfapi.db`（容器內是 `/data/huzfapi.db`） |

如果設過 `HUZFAPI_PROXY_HOME`，設定目錄就是該變數的值。

面板的 **設定 → 版本資訊 → 資料檔案** 一欄顯示的就是這個檔案的完整路徑
（還能登入時先記下來最省事）。

## 三、刪除管理員記錄

管理員存在 `kv` 表裡，鍵名是 **`panelAdmin`**。

### 有 `sqlite3` 指令

```bash
# Windows / macOS / Linux 桌面端與服務端
sqlite3 ~/.huzfapi/huzfapi.db "DELETE FROM kv WHERE key='panelAdmin';"

# Windows 的路徑寫法（PowerShell 或 CMD）
sqlite3 "%USERPROFILE%\.huzfapi\huzfapi.db" "DELETE FROM kv WHERE key='panelAdmin';"

# Docker：先停容器，再從主機的 data 目錄刪
docker compose stop
sqlite3 ./data/huzfapi.db "DELETE FROM kv WHERE key='panelAdmin';"
```

### 沒有 `sqlite3`

任一 SQLite 圖形工具都可以（DB Browser for SQLite、DBeaver、Navicat 等）：
開啟 `huzfapi.db` → 找到 `kv` 表 → 刪除 `key` 等於 `panelAdmin` 的那一列 →
儲存 / 寫入。

也可以用 Python（大多數系統內建）：

```bash
python -c "import sqlite3,os; p=os.path.expanduser('~/.huzfapi/huzfapi.db'); c=sqlite3.connect(p); c.execute(\"DELETE FROM kv WHERE key='panelAdmin'\"); c.commit(); c.close(); print('done')"
```

## 四、重新啟動並重新登入

重新啟動程式（Docker 用 `docker compose start`），開啟面板：

- 若部署時設定了 `HUZFAPI_ADMIN_USER` / `HUZFAPI_ADMIN_PASSWORD`（或 `_HASH`），會用它們重新播種管理員；
- 否則會自動重新建立預設管理員 **`huzf` / `huzf`**。

開啟面板會自動跳到登入頁，用上述帳號登入後，立即到 **設定 → 帳戶 → 修改密碼** 設定新密碼。

## 五、注意：環境變數只在首次生效

如果部署時設定過：

```bash
HUZFAPI_ADMIN_USER=admin
HUZFAPI_ADMIN_PASSWORD=your-password
```

它們**只用於首次播種** —— 資料庫裡第一次沒有管理員時寫入一次，之後完全以資料庫
為準（這樣才能在面板裡改密碼）。因此：

- 改掉這兩個環境變數**不會**改掉已註冊的密碼；
- 刪掉 `panelAdmin` 記錄後重新啟動，若環境變數還在，會用它們**重新播種**一個管理員
  帳號 —— 這時「新密碼」就是環境變數裡那個。

如果不希望它自動重建，先把環境變數從部署設定裡去掉再重新啟動（去掉後全新空庫會改用預設管理員 `huzf` / `huzf`）。

同一組設定裡還有 `HUZFAPI_ADMIN_PASSWORD_HASH`（bcrypt 雜湊，優先於明文密碼），
行為與上面一致。

## 六、安全提醒

刪掉管理員記錄後，空庫在重新啟動時會重新播種管理員：設定了環境變數則用環境變數，否則回落到公開的預設憑據 `huzf` / `huzf`：

- 服務端 / Docker：**任何能存取面板連接埠的人都能用預設憑據登入並接管管理面**。
  刪完請立刻重新啟動，並用預設憑據登入後馬上改成強密碼；公網部署應在重新啟動前預設環境變數。
- 桌面端：預設僅本機可存取；若開啟了「同時開放網頁管理面板」，可達裝置同樣能用
  預設憑據登入，請立刻改密。

如果不小心把資料庫改壞了，先別繼續操作：資料庫檔案旁邊可能還有
`backups/` 目錄（整庫還原前自動產生的安全備份），裡面的 `pre-restore-*.db`
可以整份拷回來替換。
