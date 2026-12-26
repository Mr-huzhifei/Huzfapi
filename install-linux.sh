#!/usr/bin/env bash
# Native Linux installer. The Docker image also uses the verified download path.
set -Eeuo pipefail

die() { printf '错误：%s\n' "$*" >&2; exit 1; }
usage() {
  cat <<'HELP'
用法：bash install-linux.sh [选项]
  默认下载最新稳定版，首次安装启用 systemd，重复运行升级并保留配置。
  --version vX.Y.Z       指定 GitHub Release 标签
  --user USER            使用已有的 Linux 登录账号运行服务
  --port PORT            首次安装的端口（默认 3065）
  --bind IPv4            首次安装的监听地址（默认 0.0.0.0）
  --upgrade              只升级已安装的受管服务
  --download-only DIR    只校验并解包到空目录，无需 root 或 systemd
  -h, --help             显示帮助
HELP
}

version=${HUZFAPI_VERSION:-latest}
port='' bind='' dest='' mode=auto
service_args=()
while (($#)); do
  case "$1" in
    --version|--user|--port|--bind|--download-only)
      [[ -n ${2:-} && $2 != -* ]] || die "$1 需要参数"
      case "$1" in
        --version) version=$2 ;;
        --user) service_args+=(--user "$2") ;;
        --port) port=$2 ;;
        --bind) bind=$2 ;;
        --download-only) dest=$2 ;;
      esac
      shift 2 ;;
    --upgrade) mode=upgrade; shift ;;
    -h|--help) usage; exit 0 ;;
    *) die "未知选项：$1，请查看 --help" ;;
  esac
done

[[ $(uname -s) == Linux ]] || die '需要 Linux。'
case "$(uname -m)" in
  x86_64|amd64) arch=amd64 ;;
  aarch64|arm64) arch=arm64 ;;
  *) die '仅提供 Linux amd64 和 arm64 安装包。' ;;
esac
for cmd in curl tar sha256sum mktemp; do
  command -v "$cmd" >/dev/null || die "缺少 $cmd"
done
base=https://github.com/Mr-huzhifei/Huzfapi/releases
if [[ $version == latest ]]; then
  url=$base/latest/download
else
  [[ $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-beta\.[0-9]+)?$ ]] || die '版本号示例：v1.0.0'
  url=$base/download/$version
fi
config=/etc/huzfapi/huzfapi.env
unit=/etc/systemd/system/huzfapi.service
if [[ -n $dest ]]; then
  [[ $mode == auto && -z $bind$port && ${#service_args[@]} == 0 ]] || die '--download-only 不接受服务参数'
  [[ ! -L $dest && ( ! -e $dest || ( -d $dest && -z $(ls -A -- "$dest") ) ) ]] || die '下载目录必须为空。'
else
  (( EUID == 0 )) || die '请在 root 的 Bash 终端运行，或下载后用 sudo bash install-linux.sh。'
  if [[ ! -d /run/systemd/system ]] || ! command -v systemctl >/dev/null; then
    die '需要运行中的 systemd，其他环境请用 Docker 或 --download-only。'
  fi
  if [[ -f $unit ]]; then
    mode=upgrade
    [[ -f $config ]] || die "缺少 $config，请先检查原服务。"
  elif [[ $mode == upgrade ]]; then
    die '未检测到已安装的 systemd 服务。'
  fi
  if [[ -e $config ]]; then
    [[ -z $port$bind ]] || die "已有配置受保护，请在 $config 中修改端口或地址。"
  fi
  port=${port:-3065}
  bind=${bind:-0.0.0.0}
  if [[ ! $port =~ ^[1-9][0-9]{0,4}$ ]] || ((port > 65535)); then die '端口范围为 1–65535。'; fi
  [[ $bind =~ ^([0-9]{1,3}\.){3}[0-9]{1,3}$ ]] || die '请输入 IPv4 地址。'
  for octet in ${bind//./ }; do
    if [[ $octet == 0?* ]] || ((10#$octet > 255)); then die '无效的 IPv4 地址。'; fi
  done
fi

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
asset=huzfapi-server-linux-$arch.tar.gz
fetch() { curl --proto '=https' --proto-redir '=https' -fLsS --retry 3 --connect-timeout 20 "$url/$1" -o "$tmp/$1"; }
printf '下载并校验 %s (%s)\n' "$asset" "$version"
fetch "$asset.sha256"
fetch "$asset"
read -r digest name < "$tmp/$asset.sha256"
[[ $digest =~ ^[a-fA-F0-9]{64}$ && $name == "$asset" ]] || die '安装包校验文件格式不正确。'
(cd "$tmp" && printf '%s  %s\n' "$digest" "$asset" | sha256sum -c -) || die 'SHA-256 校验失败，已停止安装。'
mkdir "$tmp/pkg"
tar --no-same-owner -xzf "$tmp/$asset" -C "$tmp/pkg"
pkg=$tmp/pkg
[[ -x $pkg/huzfapi-server && -s $pkg/ui/index.html && -s $pkg/install.sh && -s $pkg/huzfapi.env.example ]] || die '发行包内容不完整。'
if [[ -n $dest ]]; then
  mkdir -p -- "$dest"
  cp -a "$pkg/." "$dest/"
  printf '已解包到 %s\n' "$dest"
  exit 0
fi

# Check the loader before stopping an existing systemd service.
if command -v ldd >/dev/null; then
  if ! libs=$(LC_ALL=C ldd "$pkg/huzfapi-server" 2>&1) || [[ $libs == *"not found"* ]]; then
    printf '%s\n' "$libs" >&2
    die '系统运行库与发行包不兼容，请使用 Docker 部署。'
  fi
fi
# Seed before the first service start. The program only imports credentials into an empty DB.
password=''
if [[ $mode == upgrade ]]; then
  service_args+=(--upgrade)
elif [[ ! -e $config ]]; then
  password=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
  [[ ${#password} == 48 ]] || die '生成随机密码失败。'
  template=$pkg/huzfapi.env.example
  sed -i "s/^HUZFAPI_HOST=.*/HUZFAPI_HOST=$bind/;s/^HUZFAPI_PROXY_PORT=.*/HUZFAPI_PROXY_PORT=$port/" "$template"
  chmod 600 "$template"
  printf '\nHUZFAPI_ADMIN_USER=huzf\nHUZFAPI_ADMIN_PASSWORD=%s\n' "$password" >> "$template"
fi
# Older packages print the factory credentials regardless of the actual configuration.
bash "$pkg/install.sh" "${service_args[@]}" | sed '/默认管理员为 huzf \/ huzf/d'
systemctl is-active --quiet huzfapi || die '启动失败，请查看 journalctl -u huzfapi。'
if [[ -n $password ]]; then
  check_host=$bind
  if [[ $check_host == 0.0.0.0 ]]; then check_host=127.0.0.1; fi
  curl --noproxy '*' -fsS --max-time 5 --retry 6 --retry-connrefused "http://$check_host:$port/health" >/dev/null ||
    die "健康检查失败，请查看 journalctl -u huzfapi 和 $config。"
  printf '首次安装的管理员为 huzf，初始密码为 %s\n请立即登录并改密。已有数据库沿用原密码。\n' "$password"
else
  printf '已保留现有配置和管理账号，配置文件为 %s\n' "$config"
fi
