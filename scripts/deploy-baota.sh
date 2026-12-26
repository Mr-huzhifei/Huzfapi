#!/usr/bin/env bash
set -Eeuo pipefail

set -- --baota "$@"
# With process substitution BASH_SOURCE is a pipe. Never resolve it against the caller's cwd.
if [[ -f ${BASH_SOURCE[0]} && ${HUZFAPI_FORCE_REMOTE:-0} != 1 ]]; then
  local_script=$(dirname -- "${BASH_SOURCE[0]}")/../install-docker.sh
  if [[ -f $local_script ]]; then exec bash "$local_script" "$@"; fi
fi
base=${HUZFAPI_INSTALL_URL:-https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main}
tmp=$(mktemp)
trap 'rm -f -- "$tmp"' EXIT
curl --proto '=https' --proto-redir '=https' -fLsS --retry 3 --connect-timeout 20 "${base%/}/install-docker.sh" -o "$tmp"
[[ -s $tmp ]] || { echo '下载的安装脚本为空' >&2; exit 1; }
bash "$tmp" "$@"
