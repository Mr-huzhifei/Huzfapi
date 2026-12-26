#!/usr/bin/env bash
set -euo pipefail

TAG="${1:?用法: scripts/release.sh vX.Y.Z [build-run-id]}"
RUN_ID="${2:-}"
BUILD_REPO="${BUILD_REPO:-Mr-huzhifei/Huzfapi}"
if [[ -n "${BUILD_TOKEN:-}" ]]; then export GH_TOKEN="$BUILD_TOKEN"; fi
if [[ -z "${HTTPS_PROXY:-}" ]]; then
  HTTPS_PROXY=$(git config --get-urlmatch http.proxy https://github.com || git config --get https.proxy || true)
  export HTTPS_PROXY
fi

cd "$(git rev-parse --show-toplevel)"
VERSION=$(node -p 'require("./package.json").version')
[[ "$TAG" == "v$VERSION" ]] || { echo '标签与当前版本不一致' >&2; exit 1; }
COMMIT=$(git rev-parse --verify "refs/tags/$TAG^{commit}")
[[ "$COMMIT" == "$(git rev-parse HEAD)" ]] || { echo '请先检出目标标签对应的提交' >&2; exit 1; }
PRERELEASE=false
if [[ "$VERSION" == *-* ]]; then PRERELEASE=true; fi

if [[ -z "$RUN_ID" ]]; then
  RUN_ID=$(gh run list --workflow=build.yml --repo "$BUILD_REPO" --commit "$COMMIT" \
    --status success --limit 1 --json databaseId --jq '.[0].databaseId // empty')
fi
[[ "$RUN_ID" =~ ^[0-9]+$ ]] || { echo '没有可用的构建记录' >&2; exit 1; }
SOURCE=$(gh run view "$RUN_ID" --repo "$BUILD_REPO" --json workflowName,headSha --jq '.workflowName + ":" + .headSha')
[[ "$SOURCE" == "build:$COMMIT" ]] || { echo '构建工作流或提交不匹配' >&2; exit 1; }

STAGE=$(mktemp -d)
trap 'rm -rf -- "$STAGE"' EXIT
git log -1 --format=%B "$COMMIT" > "$STAGE/notes.md"
grep -q '[^[:space:]]' "$STAGE/notes.md" || { echo '缺少更新日志' >&2; exit 1; }
gh run download "$RUN_ID" --repo "$BUILD_REPO" --dir "$STAGE/artifacts"
mkdir "$STAGE/dist"
for artifact in macos-universal windows-nsis linux-desktop linux-server-amd64 linux-server-arm64 windows-server-amd64; do
  cp "$STAGE/artifacts/$artifact/"* "$STAGE/dist/"
done
GITHUB_SHA="$COMMIT" node scripts/verify-packages.mjs "$STAGE/dist"
diff -q "$STAGE/artifacts/package-manifest/Huzfapi-$VERSION-manifest.md" "$STAGE/dist/Huzfapi-$VERSION-manifest.md"

if ! DRAFT=$(gh release view "$TAG" --repo "$BUILD_REPO" --json isDraft --jq '.isDraft'); then
  gh release create "$TAG" --repo "$BUILD_REPO" --verify-tag --draft --prerelease="$PRERELEASE" \
    --title "Huzfapi $VERSION" --notes-file "$STAGE/notes.md"
  DRAFT=true
fi
if [[ "$DRAFT" == true ]]; then
  gh release upload "$TAG" "$STAGE/dist/"* --repo "$BUILD_REPO" --clobber
fi
gh release download "$TAG" --repo "$BUILD_REPO" --dir "$STAGE/remote"
diff -qr "$STAGE/dist" "$STAGE/remote"
if [[ "$DRAFT" == true ]]; then
  gh release edit "$TAG" --repo "$BUILD_REPO" --draft=false --prerelease="$PRERELEASE" \
    --title "Huzfapi $VERSION" --notes-file "$STAGE/notes.md"
fi
STATE=$(gh release view "$TAG" --repo "$BUILD_REPO" --json isDraft,isPrerelease --jq '[.isDraft,.isPrerelease] | @tsv')
[[ "$STATE" == "false"$'\t'"$PRERELEASE" ]] || { echo 'Release 状态不符' >&2; exit 1; }
echo "已核对 $TAG 的 7 个包、7 个校验文件和版本清单"
