#!/usr/bin/env bash
# Huzfapi for Linux + Docker Compose. install.sh defaults to the Baota layout.
set -Eeuo pipefail
readonly default_branch=main
die() { printf '错误：%s\n' "$*" >&2; exit 1; }
usage() {
  cat <<HELP
用法：bash install-docker.sh [--proxy | --baota] [选项]
  默认通过 Docker Compose 运行已校验的 Linux 发行包，不在服务器上编译 Rust。
  --proxy                同时运行 Caddy。无域名使用 HTTP，有域名自动申请 HTTPS
  --baota                使用宝塔目录，提供域名时生成 Nginx 反代片段
  --domain HOST          反向代理的完整域名，如 api.example.com
  --http-port PORT       无域名的 Caddy HTTP 端口（默认 80）
  --http-bind IPv4       无域名的 Caddy 监听地址（默认 0.0.0.0）
  --port PORT            宿主机后端端口（默认 3065）
  --bind IPv4            直连的监听地址（默认 0.0.0.0，反代强制 127.0.0.1）
  --dir PATH             绝对路径，默认 /opt/huzfapi-docker，宝塔为 /www/wwwroot/huzfapi
  --admin-user USER      首次部署的管理员（默认 huzf）
  --admin-password PASS  首次部署的密码，默认自动生成，推荐保留自动生成
  --install-docker       未安装 Docker 时运行 get.docker.com 官方安装脚本
  --version vX.Y.Z       指定发行包版本（默认 latest）
  --build                改为使用仓库源码构建镜像
  --repo URL             自定义 Git 仓库
  --branch NAME          部署仓库的 Git 分支（默认 $default_branch，可用 HUZFAPI_BRANCH 指定）
  --skip-update          重用本地代码，跳过 git fetch
  -h, --help             显示帮助
HELP
}

mode=docker
repo=${HUZFAPI_REPO_URL:-https://github.com/Mr-huzhifei/Huzfapi.git}
branch=${HUZFAPI_BRANCH:-$default_branch}
dir=${HUZFAPI_DIR:-}
port=${HUZFAPI_HOST_PORT:-}
bind=${HUZFAPI_BIND_ADDRESS:-}
domain=${HUZFAPI_DOMAIN:-}
http_port=${HUZFAPI_HTTP_PORT:-}
http_bind=${HUZFAPI_HTTP_BIND:-}
admin=${HUZFAPI_ADMIN_USER:-}
password=${HUZFAPI_ADMIN_PASSWORD:-}
version=${HUZFAPI_VERSION:-}
install_docker=${HUZFAPI_INSTALL_DOCKER:-0}
skip_update=${HUZFAPI_SKIP_UPDATE:-0}
build=0
while (($#)); do
  case "$1" in
    --proxy|--baota)
      [[ $mode == docker ]] || die '请只选择一种部署模式。'
      mode=${1#--}; shift ;;
    --install-docker) install_docker=1; shift ;;
    --skip-update) skip_update=1; shift ;;
    --build) build=1; shift ;;
    --dir|--repo|--branch|--port|--bind|--domain|--http-port|--http-bind|--admin-user|--admin-password|--version)
      [[ -n ${2:-} && $2 != -* && $2 != *$'\n'* && $2 != *$'\r'* ]] || die "$1 需要参数"
      case "$1" in
        --dir) dir=$2 ;;
        --repo) repo=$2 ;;
        --branch) branch=$2 ;;
        --port) port=$2 ;;
        --bind) bind=$2 ;;
        --domain) domain=$2 ;;
        --http-port) http_port=$2 ;;
        --http-bind) http_bind=$2 ;;
        --admin-user) admin=$2 ;;
        --admin-password) password=$2 ;;
        --version) version=$2 ;;
      esac
      shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) die "未知选项：$1，请查看 --help" ;;
  esac
done

valid_port() { [[ $1 =~ ^[1-9][0-9]{0,4}$ ]] && (( $1 <= 65535 )); }
valid_ipv4() {
  local part
  [[ $1 =~ ^([0-9]{1,3}\.){3}[0-9]{1,3}$ ]] || return 1
  for part in ${1//./ }; do
    if [[ $part == 0?* ]] || ((10#$part > 255)); then return 1; fi
  done
}
if [[ $mode == baota ]]; then dir=${dir:-/www/wwwroot/huzfapi}; else dir=${dir:-/opt/huzfapi-docker}; fi
[[ $dir == /* && $dir != / && $dir != *$'\n'* && ! -L $dir ]] || die '部署目录必须是绝对路径，不能是根目录或符号链接。'
[[ $mode != docker || -z $domain ]] || die '域名请用 install-proxy.sh --domain 或 install.sh --domain。'
[[ $mode == proxy || -z $http_port$http_bind ]] || die '仅 Caddy 支持 --http-port 和 --http-bind。'
[[ $build == 0 || -z $version ]] || die '--build 与 --version 不能同时使用。'

# Preserve an existing deployment, including a previous loopback binding.
envfile=$dir/.env
[[ ! -L $envfile && ! -L $dir/data ]] || die '请先检查 .env 或 data 符号链接。'
get_env() {
  if [[ -f $envfile ]]; then sed -n "s/^$1=//p" "$envfile" | tail -n 1; fi
}
previous=$(get_env HUZFAPI_DEPLOY_MODE)
[[ -z $previous || $mode == "$previous" ]] || die "此目录原先使用 $previous 模式，请使用对应入口重跑，避免更改对外端口。"
port=${port:-$(get_env HUZFAPI_HOST_PORT)}
port=${port:-3065}
domain=${domain:-$(get_env HUZFAPI_DOMAIN)}
if [[ -n $domain ]]; then
  [[ $mode != docker && ${#domain} -le 253 && $domain =~ ^([A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?\.)+[A-Za-z]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?$ ]] || die '请填写完整域名，不含协议、端口或路径。'
  [[ -z $http_port$http_bind ]] || die '自动 HTTPS 需要使用标准的 80 和 443 端口。'
fi
if [[ $mode == proxy || -n $domain ]]; then
  [[ -z $bind || $bind == 127.0.0.1 ]] || die '反代模式只允许 --bind 127.0.0.1。'
  bind=127.0.0.1
  [[ -z $(get_env HUZFAPI_TLS_CERT)$(get_env HUZFAPI_TLS_KEY) ]] || die '反代需要 HTTP 后端，请先检查 .env 内置 TLS。'
else
  bind=${bind:-$(get_env HUZFAPI_BIND_ADDRESS)}
  bind=${bind:-0.0.0.0}
fi
valid_ipv4 "$bind" || die '无效的 IPv4 地址。'
valid_port "$port" || die '端口范围为 1–65535。'
if [[ $mode == proxy ]]; then
  if [[ -z $domain ]]; then
    http_port=${http_port:-$(get_env HUZFAPI_HTTP_PORT)}
    http_bind=${http_bind:-$(get_env HUZFAPI_HTTP_BIND)}
  fi
  http_port=${http_port:-80}
  http_bind=${http_bind:-0.0.0.0}
  if ! valid_port "$http_port" || ! valid_ipv4 "$http_bind"; then die '无效的 Caddy 地址或端口。'; fi
  [[ $http_port != "$port" && ( -z $domain || $port != 443 ) ]] || die '反代端口和后端端口冲突。'
fi
if [[ $build == 0 && -z $version ]]; then
  version=$(get_env HUZFAPI_VERSION)
  if [[ $(get_env HUZFAPI_DOCKERFILE) == Dockerfile ]]; then build=1; fi
fi
version=${version:-latest}
[[ $version == latest || $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-beta\.[0-9]+)?$ ]] || die '版本号示例：v1.0.0'
[[ -z $admin || $admin =~ ^[A-Za-z0-9_@.-]{1,64}$ ]] || die '管理员名称只能包含字母、数字和 _ @ . -'
if [[ -n $password ]]; then
  [[ $password != *"'"* && $password != *\\* && $password != *[[:space:]]* ]] || die '自定义密码不能含有单引号、反斜杠或空白。'
  bytes=$(printf '%s' "$password" | wc -c)
  (( bytes >= 8 && bytes <= 72 )) || die '管理员密码需为 8–72 字节。'
fi
[[ $(uname -s) == Linux ]] || die '需要 Linux。'
(( EUID == 0 )) || die '请在 root 的 Bash 终端运行。'
for cmd in curl git; do command -v "$cmd" >/dev/null || die "缺少 $cmd，请先安装。"; done
git check-ref-format --branch "$branch" >/dev/null || die '无效的 Git 分支名。'
[[ ! -e $dir || -d $dir/.git || ( -d $dir && -z $(ls -A -- "$dir") ) ]] || die "目标目录非空或不是目录：$dir"
if [[ -d $dir/.git ]]; then
  [[ $(git -C "$dir" remote get-url origin) == "$repo" ]] || die '现有目录的 Git 远端不一致，请核对 --repo。'
  [[ $(git -C "$dir" branch --show-current) == "$branch" ]] || die '分支不同，已保留当前目录。请检查 --branch。'
fi

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
if ! command -v docker >/dev/null; then
  [[ $install_docker == 1 ]] || die '请先安装 Docker 和 Compose，或加 --install-docker。'
  curl --proto '=https' --proto-redir '=https' -fsSL --retry 3 https://get.docker.com -o "$tmp/docker.sh"
  sh "$tmp/docker.sh"
fi
if ! docker info >/dev/null 2>&1; then
  if command -v systemctl >/dev/null; then systemctl start docker; fi
  docker info >/dev/null 2>&1 || die '请先启动 Docker。'
fi
if docker compose version >/dev/null 2>&1; then compose=(docker compose)
elif command -v docker-compose >/dev/null; then compose=(docker-compose)
else die '请安装 Docker Compose。'; fi

if [[ ! -d $dir/.git ]]; then
  mkdir -p -- "$(dirname -- "$dir")"
  git clone --depth=1 --branch "$branch" -- "$repo" "$dir"
elif [[ $skip_update != 1 ]]; then
  changes=$(git -C "$dir" status --porcelain --untracked-files=no)
  [[ -z $changes ]] || die '仓库有本地修改，请先处理或使用 --skip-update。'
  git -C "$dir" fetch origin "$branch"
  git -C "$dir" merge --ff-only FETCH_HEAD
fi
cd -- "$dir"
[[ -f docker-compose.yml && -f packaging/docker/Dockerfile.release && -f install-linux.sh ]] || die '仓库缺少部署文件，请核对分支。'
umask 077
mkdir -p data
chmod 700 data
generated=0
# Keep unrelated settings byte-for-byte, and never evaluate .env as shell code.
if [[ -f $envfile ]]; then cp "$envfile" "$tmp/env"; else : > "$tmp/env"; fi
put_env() {
  local key=$1 value=$2
  [[ $value != *$'\n'* && $value != *$'\r'* ]] || die "$key 不能包含换行。"
  sed -i "/^$key=/d" "$tmp/env"
  printf '%s=%s\n' "$key" "$value" >> "$tmp/env"
}
if [[ -s $tmp/env && -n $(tail -c 1 "$tmp/env") ]]; then printf '\n' >> "$tmp/env"; fi
if [[ -z $(get_env HUZFAPI_ADMIN_USER) ]]; then
  put_env HUZFAPI_ADMIN_USER "${admin:-huzf}"
fi
if [[ -z $(get_env HUZFAPI_ADMIN_PASSWORD) ]]; then
  if [[ -z $password ]]; then
    password=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
    [[ ${#password} == 48 ]] || die '生成随机密码失败。'
    generated=1
  fi
  put_env HUZFAPI_ADMIN_PASSWORD "'$password'"
fi
if [[ -z $(get_env TZ) ]]; then put_env TZ "${TZ:-Asia/Shanghai}"; fi
put_env HUZFAPI_DEPLOY_MODE "$mode"
put_env HUZFAPI_BIND_ADDRESS "$bind"
put_env HUZFAPI_HOST_PORT "$port"
put_env HUZFAPI_DOMAIN "$domain"
put_env HUZFAPI_PROXY_PORT 3065
put_env HUZFAPI_VERSION "$version"
if (( build )); then
  put_env HUZFAPI_DOCKERFILE Dockerfile
else
  put_env HUZFAPI_DOCKERFILE packaging/docker/Dockerfile.release
fi
files=docker-compose.yml
if [[ $mode == proxy ]]; then
  files+=:docker-compose.proxy.yml
  if [[ -n $domain ]]; then files+=:docker-compose.https.yml; fi
  put_env HUZFAPI_SITE "${domain:-:80}"
  put_env HUZFAPI_HTTP_PORT "$http_port"
  put_env HUZFAPI_HTTP_BIND "$http_bind"
fi
put_env COMPOSE_FILE "$files"

# Compose gives the parent shell precedence over .env. Use only the values just validated.
unset COMPOSE_FILE HUZFAPI_BIND_ADDRESS HUZFAPI_HOST_PORT HUZFAPI_PROXY_PORT HUZFAPI_DOCKERFILE \
  HUZFAPI_HTTP_BIND HUZFAPI_HTTP_PORT HUZFAPI_SITE HUZFAPI_ADMIN_USER HUZFAPI_ADMIN_PASSWORD \
  HUZFAPI_TLS_CERT HUZFAPI_TLS_KEY HUZFAPI_VERSION
run_compose() {
  COMPOSE_FILE="$files" "${compose[@]}" --env-file "$tmp/env" "$@"
}
run_compose config --quiet
if (( build )); then
  run_compose build huzfapi
else
  run_compose build --build-arg "HUZFAPI_VERSION=$version" --build-arg "HUZFAPI_REFRESH=$(date +%s)" huzfapi
fi
# Leave an existing .env untouched on validation or build failure.
install -m 600 "$tmp/env" "$envfile"
run_compose up -d --no-build

host=$bind
if [[ $host == 0.0.0.0 ]]; then host=127.0.0.1; fi
scheme=http
curl_args=()
if [[ -n $(get_env HUZFAPI_TLS_CERT) && -n $(get_env HUZFAPI_TLS_KEY) ]]; then
  scheme=https
  curl_args=(-k)
fi
probe() {
  local url=$1 attempts=$2 status
  shift 2
  while ((attempts--)); do
    if status=$(curl --noproxy '*' --max-time 4 -s -o /dev/null -w '%{http_code}' "$@" "$url") && [[ $status == 200 ]]; then
      printf '健康检查通过 %s\n' "$url"
      return 0
    fi
    sleep 2
  done
  run_compose ps >&2 || true
  die "$url 未通过检查。请在 $dir 运行 docker compose logs --tail=80。"
}
probe "$scheme://$host:$port/health" 60 "${curl_args[@]}"
address="$scheme://$bind:$port/"
if [[ $mode == proxy ]]; then
  if [[ -n $domain ]]; then
    address="https://$domain/"
    printf '等待证书签发，请确认 DNS 正确，且 80、443 端口可访问。\n'
    probe "${address}health" 90 --resolve "$domain:443:127.0.0.1"
  else
    host=$http_bind
    if [[ $host == 0.0.0.0 ]]; then host=127.0.0.1; fi
    address="http://$http_bind:$http_port/"
    probe "http://$host:$http_port/health" 30
  fi
elif [[ $mode == baota && -n $domain ]]; then
  cat > "$tmp/nginx" <<EOF
# $domain: replace the existing location / in the site's server block.
location / {
    proxy_pass http://127.0.0.1:$port;
    proxy_http_version 1.1;
    proxy_set_header Host \$host;
    proxy_set_header X-Real-IP \$remote_addr;
    proxy_set_header X-Forwarded-For \$remote_addr;
    proxy_set_header X-Forwarded-Proto \$scheme;
    proxy_set_header Upgrade \$http_upgrade;
    proxy_set_header Connection \$http_connection;
    proxy_buffering off;
    proxy_request_buffering off;
    gzip off;
    proxy_read_timeout 3600s;
    proxy_send_timeout 3600s;
}
EOF
  install -m 600 "$tmp/nginx" "$dir/baota-reverse-proxy.conf"
  printf '请将 %s/baota-reverse-proxy.conf 放入宝塔站点 %s 的 server 块，检查并重载 Nginx。\n' "$dir" "$domain"
fi

printf '部署目录：%s\n面板地址：%s\n' "$dir" "${address/0.0.0.0/<服务器IP>}"
if ((generated)); then
  printf '初次安装账号：%s\n初始密码：%s\n请立即登录修改密码。已有数据库沿用原账号密码。\n' "$(get_env HUZFAPI_ADMIN_USER)" "$password"
else
  printf '已有数据库沿用原账号密码。首次安装使用 .env 中的管理员设置。\n'
fi
