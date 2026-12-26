#!/usr/bin/env sh
# install.sh — one-line installer for prebuilt meow binaries.
#
#   curl -fsSL https://raw.githubusercontent.com/SachinyadavAug20/Meow/main/install.sh | sh
#
# Detects OS/arch, fetches the latest GitHub Release, downloads the matching
# archive, verifies SHA256 if checksums.txt is present, installs meow into
# ~/.local/bin/meow (or $MEOW_INSTALL_DIR), makes it executable, and prints
# PATH instructions when needed.
#
# Archive names match .github/workflows/release.yml:
#   meow-<tag>-<target>.tar.gz   (Linux / macOS)
#   meow-<tag>-<target>.zip      (Windows, handled by install.ps1)

set -eu

REPO="SachinyadavAug20/Meow"
API="https://api.github.com/repos/${REPO}/releases/latest"

# ---------------- detect OS / arch ----------------
os=$(uname -s | tr '[:upper:]' '[:lower:]')
arch=$(uname -m)

case "$os" in
  linux) os_id="unknown-linux-gnu" ;;
  darwin)  os_id="apple-darwin" ;;
  *)
    echo "Unsupported OS: $os (install.sh supports Linux and macOS only)." >&2
    echo "Windows: use install.ps1. From source: cargo install --path crates/meow-app --locked --force" >&2
    exit 1
    ;;
esac

case "$arch" in
  x86_64) arch_id="x86_64" ;;
  aarch64|arm64) arch_id="aarch64" ;;
  *)
    echo "Unsupported arch: $arch" >&2
    exit 1
    ;;
esac

# On macOS prefer the Apple Silicon build when running on Apple Silicon.
if [ "$os_id" = "apple-darwin" ]; then
  if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = "1" ]; then
    arch_id="aarch64"
  else
    arch_id="x86_64"
  fi
fi

target="${arch_id}-${os_id}"

# ---------------- install dir ----------------
install_dir="${MEOW_INSTALL_DIR:-$HOME/.local/bin}"
mkdir -p "$install_dir"

# ---------------- fetch latest release ----------------
echo "Fetching latest release for ${target} from ${API} ..."
payload=$(curl -fsSL "$API") || {
  echo "Failed to contact the GitHub API." >&2
  exit 1
}

tag=$(printf '%s' "$payload" \
  | grep -o '"tag_name": *"[^"]*"' \
  | sed 's/.*"tag_name": *"\([^"]*\)".*/\1/' \
  | head -n 1)

if [ -z "$tag" ]; then
  echo "No release is tagged yet for ${REPO}; nothing to install." >&2
  echo "Install from source instead:" >&2
  echo "  cargo install --path crates/meow-app --locked --force" >&2
  exit 1
fi

archive="meow-${tag}-${target}.tar.gz"
url="https://github.com/${REPO}/releases/download/${tag}/${archive}"

tmpdir=$(mktemp -d)
trap 'rm -rf "$tmpdir"' EXIT
archive_path="$tmpdir/$archive"

echo "Downloading ${url} ..."
curl -fsSL -o "$archive_path" "$url" || {
  echo "Download failed. Is the asset published for ${target}?" >&2
  exit 1
}

# ---------------- optional SHA256 verification ----------------
checksums_url="https://github.com/${REPO}/releases/download/${tag}/checksums.txt"
checksums_path="$tmpdir/checksums.txt"
if curl -fsSL -o "$checksums_path" "$checksums_url" 2>/dev/null; then
  expected=$(grep -F "$archive" "$checksums_path" | head -n 1 | awk '{print $1}')
  if [ -n "$expected" ]; then
    actual=$(sha256sum "$archive_path" 2>/dev/null | awk '{print $1}')
    if [ -z "$actual" ] || ! printf '%s' "$actual" | grep -qE '^[0-9a-f]{64}$'; then
      actual=$(shasum -a 256 "$archive_path" 2>/dev/null | awk '{print $1}')
    fi
    if [ -z "$actual" ] || [ "$actual" != "$expected" ]; then
      echo "SHA256 checksum mismatch for ${archive}" >&2
      exit 1
    fi
    echo "SHA256 verified."
  fi
fi

# ---------------- extract + install ----------------
tar -xzf "$archive_path" -C "$tmpdir"
cp "$tmpdir/meow" "$install_dir/meow"
chmod +x "$install_dir/meow"

echo "Installed meow to ${install_dir}/meow"
case ":$PATH:" in
  *":${install_dir}:"*) ;;
  *)
    echo "Note: ${install_dir} is not on your PATH. Add it, e.g.:" >&2
    echo "  export PATH=\"${install_dir}:\$PATH\"" >&2
    ;;
esac
