#!/usr/bin/env bash
# Installs the Cyrius toolchain that cyrius.cyml pins, for CI. The release's tarball, which has its installer in it,
# must have the sum in scripts/toolchain.sha256, so a commit of this repository fixes every byte that runs. The version
# is named in cyrius.cyml alone.
#
#   bash scripts/toolchain.sh          # into $CYRIUS_HOME, or ~/.cyrius
#   bash scripts/toolchain.sh --pin    # after a change of the pin in cyrius.cyml: writes the sum of the new release
#
# --pin takes the sum from the release's SHA256SUMS after the cyrsign on PATH has verified the signature of that file.
set -euo pipefail
cd "$(dirname "$0")/.."
SUMS=scripts/toolchain.sha256
# keys/cyrius-release.ed25519.pub in the toolchain's repository.
KEY=adbde6b11ccf8d86dc760387fa7f4dfbe3942fa318e459fb6e62d1536e254008
VERSION=$(sed -n 's/^cyrius = "\([0-9.]*\)"$/\1/p' cyrius.cyml)
[ -n "$VERSION" ] || { echo "$0: cyrius.cyml pins no toolchain"; exit 1; }
NAME=cyrius-$VERSION-x86_64-linux
FROM=https://github.com/MacCracken/cyrius/releases/download/$VERSION
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT

# To a file first: what is cut short on the way is never run.
fetch() { curl -sSfL --retry 3 -o "$work/$1" "$FROM/$1"; }

case ${1:-} in
    --pin)
        fetch SHA256SUMS
        fetch SHA256SUMS.sig
        echo "$KEY" > "$work/key"
        cyrsign verify "$work/SHA256SUMS" "$work/SHA256SUMS.sig" "$work/key"
        grep "  $NAME.tar.gz\$" "$work/SHA256SUMS" > "$work/sum"
        cp "$work/sum" "$SUMS"
        cat "$SUMS"
        ;;
    "")
        grep -q "  $NAME.tar.gz\$" "$SUMS" || { echo "$0: $SUMS has no sum for $VERSION: run $0 --pin"; exit 1; }
        fetch "$NAME.tar.gz"
        (cd "$work" && sha256sum --check --strict -) < "$SUMS"
        tar xzf "$work/$NAME.tar.gz" -C "$work" "$NAME/install.sh"
        CYRIUS_VERSION=$VERSION CYRIUS_INSTALL_TARBALL="$work/$NAME.tar.gz" sh "$work/$NAME/install.sh"
        "${CYRIUS_HOME:-$HOME/.cyrius}/bin/cyrius" version | grep -x "cyrius $VERSION"
        ;;
    *) echo "usage: $0 [--pin]"; exit 2 ;;
esac
