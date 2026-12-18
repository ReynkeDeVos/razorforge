#!/bin/sh
set -eu
cd "$(dirname "$0")"
ide=${1:-/opt/rider}
out="$PWD/../../target"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/RazorForge/lib" "$tmp/RazorForge/bin"
javac --release 21 -proc:none -cp "$ide/lib/*" -d "$tmp/classes" RazorForge.java FormatAction.java
jar cf "$tmp/RazorForge/lib/razorforge.jar" META-INF/plugin.xml -C "$tmp/classes" .
install -m755 "$out/release/razorforge" "$tmp/RazorForge/bin/"
if [ -f ../vscode/bin/razorforge-NOTICES.txt ]; then
  cp ../vscode/bin/razorforge-NOTICES.txt "$tmp/RazorForge/"
fi
cd "$tmp"
zip -qr "$out/razorforge-jetbrains-0.1.4-linux-x64.zip" RazorForge
