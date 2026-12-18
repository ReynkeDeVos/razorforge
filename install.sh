#!/bin/sh
# Install one release into user-owned paths. Never replace an editor config.
set -eu
version=0.1.3
base=https://github.com/ReynkeDeVos/razorforge/releases/download/v$version
config=${XDG_CONFIG_HOME:-"$HOME/.config"}
dir=${XDG_DATA_HOME:-"$HOME/.local/share"}/razorforge/$version
case "${1:-}" in
  nvim) dest="$config/${NVIM_APPNAME:-nvim}/plugin/razorforge.lua"; src=neovim/razorforge.lua ;;
  lazyvim) dest="$config/${NVIM_APPNAME:-nvim}/lua/plugins/razorforge.lua"; src=lazyvim/razorforge.lua ;;
  helix) dest="$config/helix/languages.toml"; src=helix/languages.toml ;;
  zed) dest="$config/zed/settings.json"; src=zed/settings.json ;;
  cli|vscode) ;;
  *) echo 'Usage: sh install.sh cli|vscode|nvim|lazyvim|helix|zed' >&2; exit 2 ;;
esac
if [ "$(uname -sm)" != "Linux x86_64" ]; then
  echo 'Prebuilt downloads require Linux x64. See the README for source builds.' >&2
  exit 1
fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
asset=razorforge-$version-linux-x64.tar.gz
if [ "$1" = vscode ]; then asset=razorforge-$version-linux-x64.vsix; fi
curl -fsSL "$base/$asset" -o "$asset"
curl -fsSL "$base/SHA256SUMS" | awk -v file="$asset" '$2 == file' | sha256sum -c -
if [ "$1" = vscode ]; then
  code --install-extension "$tmp/$asset"
  exit
fi
tar -xzf "$asset"
./razorforge --version
if [ "$1" = cli ]; then
  install -Dm755 razorforge "$HOME/.local/bin/razorforge"
  echo "Installed $HOME/.local/bin/razorforge. Make sure ~/.local/bin is on PATH."
  exit
fi
# The path is embedded in a double-quoted Lua, TOML or JSON string.
case "$dir" in
  /*) ;;
  *) echo 'Use an absolute XDG_DATA_HOME.' >&2; exit 1 ;;
esac
case "$dir" in *[!a-zA-Z0-9_./' '-]*) echo 'Use a simple XDG_DATA_HOME path.' >&2; exit 1 ;; esac
install -Dm755 razorforge "$dir/razorforge"
command=razorforge
if [ "$1" = helix ]; then
  command=razorforge-helix
  install -m755 editors/helix/razorforge-helix "$dir/$command"
fi
mkdir -p "$(dirname "$dest")"
sed "/command/s@\"$command\"@\"$dir/$command\"@g" "editors/$src" > snippet
if [ -f "$dest" ] && cmp -s snippet "$dest"; then
  echo "Already set up in $dest"
elif [ -e "$dest" ] || [ -L "$dest" ]; then
  install -m644 snippet "$dir/$1.snippet"
  echo "Kept $dest unchanged. Merge $dir/$1.snippet into it, then restart your editor."
else
  (set -C; cat snippet > "$dest")
  echo "Created $dest. Restart your editor."
fi
