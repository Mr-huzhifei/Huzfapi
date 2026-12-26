#!/usr/bin/env bash
set -Eeuo pipefail

target=install-docker.sh
case ${1:-} in
  --linux) target=install-linux.sh; shift ;;
  --docker) shift ;;
  --proxy|--baota) ;;
  --help|-h)
    printf '%s\n' '用法：bash install.sh [--baota | --linux | --docker | --proxy] [选项]' \
      '默认使用宝塔 Docker 部署。各模式的参数请用对应模式加 --help 查看。'
    exit 0 ;;
  *) set -- --baota "$@" ;;
esac
# With process substitution BASH_SOURCE is a pipe. Never resolve it against the caller's cwd.
if [[ -f ${BASH_SOURCE[0]} && ${HUZFAPI_FORCE_REMOTE:-0} != 1 ]]; then
  local_script=$(dirname -- "${BASH_SOURCE[0]}")/$target
  if [[ -f $local_script ]]; then exec bash "$local_script" "$@"; fi
fi
base=${HUZFAPI_INSTALL_URL:-https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main}
tmp=$(mktemp)
trap 'rm -f -- "$tmp"' EXIT
curl --proto '=https' --proto-redir '=https' -fLsS --retry 3 --connect-timeout 20 "${base%/}/$target" -o "$tmp"
[[ -s $tmp ]] || { echo '下载的安装脚本为空' >&2; exit 1; }
bash "$tmp" "$@"
