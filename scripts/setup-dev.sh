#!/usr/bin/env bash
set -euo pipefail

ZIG_VERSION="0.17.1"
ZIG_X86_64_URL="https://ziglang.org/download/${ZIG_VERSION}/zig-x86_64-linux-${ZIG_VERSION}.tar.xz"
ZIG_X86_64_SHA256="3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a"
ZIG_AARCH64_URL="https://ziglang.org/download/${ZIG_VERSION}/zig-aarch64-linux-${ZIG_VERSION}.tar.xz"
ZIG_AARCH64_SHA256="a1546d5646eb184437918d6635ca6b762a0e889eac09cef720ee7a1ed3fe7795"

USE_ZIG_CC=0
DO_VERIFY=0

usage() {
  cat <<'EOF'
Usage: ./scripts/setup-dev.sh [options]

Installation simple et idempotente des prerequis de developpement pour Mahjatro.

Options:
  --zig-cc   Installe Zig (version epinglee, verifiee SHA-256) comme wrapper `cc`
             sans privileges root si aucun compilateur C fonctionnel n'est present.
  --verify   Execute `cargo test`, `cargo check` et le build WASM release a la fin.
  -h, --help Affiche cette aide.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --zig-cc)
      USE_ZIG_CC=1
      ;;
    --verify)
      DO_VERIFY=1
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Option inconnue : $1" >&2
      usage >&2
      exit 2
      ;;
  esac
  shift
done

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Choose a user-writable bin directory already on PATH when available.
case ":${PATH}:" in
  *":${HOME}/local/bin:"*)
    INSTALL_ROOT="${HOME}/local"
    BIN_DIR="${HOME}/local/bin"
    ;;
  *)
    INSTALL_ROOT="${HOME}/.local"
    BIN_DIR="${HOME}/.local/bin"
    case ":${PATH}:" in
      *":${BIN_DIR}:"*) ;;
      *) export PATH="${BIN_DIR}:${PATH}" ;;
    esac
    ;;
esac

mkdir -p "$BIN_DIR"

TMP_ARCHIVE=""
cleanup() {
  if [ -n "$TMP_ARCHIVE" ] && [ -f "$TMP_ARCHIVE" ]; then
    rm -f "$TMP_ARCHIVE"
  fi
}
trap cleanup EXIT

verify_sha256() {
  local file="$1"
  local expected="$2"
  local actual=""
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$file" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$file" | awk '{print $1}')"
  else
    echo "Erreur : sha256sum ou shasum requis pour verifier l'integrite de Zig." >&2
    exit 1
  fi
  if [ "$actual" != "$expected" ]; then
    echo "Erreur : somme SHA-256 invalide pour ${file}" >&2
    echo "  attendu : ${expected}" >&2
    echo "  obtenu  : ${actual}" >&2
    exit 1
  fi
}

install_zig_cc() {
  local arch url expected zig_dir
  arch="$(uname -m)"
  case "$arch" in
    x86_64|amd64)
      url="$ZIG_X86_64_URL"
      expected="$ZIG_X86_64_SHA256"
      ;;
    aarch64|arm64)
      url="$ZIG_AARCH64_URL"
      expected="$ZIG_AARCH64_SHA256"
      ;;
    *)
      echo "Erreur : architecture Linux non supportee pour --zig-cc : ${arch}" >&2
      exit 1
      ;;
  esac

  zig_dir="${INSTALL_ROOT}/zig"
  if [ -x "${zig_dir}/zig" ] && "${zig_dir}/zig" version >/dev/null 2>&1; then
    echo "[ok] Zig deja present dans ${zig_dir} ($("${zig_dir}/zig" version))"
  else
    echo "[..] Telechargement de Zig ${ZIG_VERSION} (${arch})..."
    TMP_ARCHIVE="$(mktemp "${TMPDIR:-/tmp}/zig-${ZIG_VERSION}.XXXXXX.tar.xz")"
    curl --proto '=https' --tlsv1.2 -fsSL "$url" -o "$TMP_ARCHIVE"
    verify_sha256 "$TMP_ARCHIVE" "$expected"

    rm -rf "$zig_dir"
    mkdir -p "$zig_dir"
    if ! tar -xJf "$TMP_ARCHIVE" -C "$zig_dir" --strip-components=1 2>/dev/null; then
      echo "[..] Fallback extraction Python tarfile (environnement confine)..."
      rm -rf "$zig_dir"
      mkdir -p "$zig_dir"
      python3 - "$TMP_ARCHIVE" "$zig_dir" <<'PY'
import sys, tarfile
src, dest = sys.argv[1], sys.argv[2]
with tarfile.open(src, "r:xz") as tf:
    for member in tf.getmembers():
        parts = member.name.split("/", 1)
        if len(parts) < 2 or not parts[1]:
            continue
        member.name = parts[1]
        if member.isdir():
            member.mode = 0o755
        elif member.isfile():
            member.mode = 0o755 if (member.mode & 0o111) else 0o644
        tf.extract(member, dest, filter="tar")
PY
    fi
    rm -f "$TMP_ARCHIVE"
    TMP_ARCHIVE=""
    echo "[ok] Zig ${ZIG_VERSION} installe dans ${zig_dir}"
  fi

  ln -sf "${zig_dir}/zig" "${BIN_DIR}/zig"
  cat > "${BIN_DIR}/cc" <<EOF
#!/bin/sh
exec "${zig_dir}/zig" cc "\$@"
EOF
  chmod +x "${BIN_DIR}/cc"
  if [ ! -e "${BIN_DIR}/gcc" ] || [ -L "${BIN_DIR}/gcc" ]; then
    ln -sf "${BIN_DIR}/cc" "${BIN_DIR}/gcc"
  fi
  "${BIN_DIR}/cc" --version >/dev/null
  echo "[ok] Wrapper cc configure via Zig (${BIN_DIR}/cc)"
}

has_usable_root_pkg_mgr() {
  if [ "$(id -u)" -eq 0 ] || (command -v sudo >/dev/null 2>&1 && sudo -n true >/dev/null 2>&1); then
    command -v apt-get >/dev/null 2>&1 \
      || command -v dnf >/dev/null 2>&1 \
      || command -v pacman >/dev/null 2>&1 \
      || command -v apk >/dev/null 2>&1
    return $?
  fi
  return 1
}

# Step A: Rustup + toolchain declared in rust-toolchain.toml
if [ -f "${HOME}/.cargo/env" ]; then
  # shellcheck disable=SC1091
  source "${HOME}/.cargo/env"
fi

if ! command -v rustup >/dev/null 2>&1; then
  echo "[..] Installation de rustup (stable + wasm32-unknown-unknown)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
    --default-toolchain stable \
    --profile minimal \
    --components rustfmt,clippy \
    --target wasm32-unknown-unknown
  # shellcheck disable=SC1091
  source "${HOME}/.cargo/env"
else
  echo "[ok] rustup deja installe ($(rustup --version | head -n 1))"
fi

# Symlink cargo binaries into BIN_DIR when ~/.cargo/bin is not already on PATH.
if [ -d "${HOME}/.cargo/bin" ]; then
  case ":${PATH}:" in
    *":${HOME}/.cargo/bin:"*) ;;
    *)
      for bin_path in "${HOME}/.cargo/bin/"*; do
        [ -e "$bin_path" ] && ln -sf "$bin_path" "${BIN_DIR}/$(basename "$bin_path")"
      done
      echo "[ok] Outils Cargo lies dans ${BIN_DIR}"
      ;;
  esac
fi

(
  cd "$REPO_ROOT"
  rustup show active-toolchain >/dev/null
  rustup target add wasm32-unknown-unknown >/dev/null
  rustup component add rustfmt clippy >/dev/null
)
echo "[ok] Toolchain Rust et cible wasm32-unknown-unknown prets"

# Step B: C compiler / linker (`cc`) for native tests & proc-macros
if command -v cc >/dev/null 2>&1 && cc --version >/dev/null 2>&1; then
  echo "[ok] Compilateur C detecte ($(command -v cc))"
elif command -v gcc >/dev/null 2>&1 && gcc --version >/dev/null 2>&1; then
  ln -sf "$(command -v gcc)" "${BIN_DIR}/cc"
  echo "[ok] cc lie vers $(command -v gcc)"
elif command -v clang >/dev/null 2>&1 && clang --version >/dev/null 2>&1; then
  ln -sf "$(command -v clang)" "${BIN_DIR}/cc"
  echo "[ok] cc lie vers $(command -v clang)"
else
  OS="$(uname -s)"
  if [ "$OS" = "Darwin" ]; then
    echo "Compilateur C manquant. Executez : xcode-select --install" >&2
    exit 1
  elif [ "$OS" = "Linux" ]; then
    if [ "$USE_ZIG_CC" -eq 1 ] || ! has_usable_root_pkg_mgr; then
      install_zig_cc
    else
      cat >&2 <<'EOF'
Compilateur C (`cc`) manquant pour les tests natifs.
Installez-le via votre gestionnaire de paquets :
  Debian/Ubuntu : sudo apt-get update && sudo apt-get install -y build-essential
  Fedora        : sudo dnf install -y gcc make
  Arch          : sudo pacman -S --needed base-devel
Ou utilisez Zig sans privileges root :
  ./scripts/setup-dev.sh --zig-cc
EOF
      exit 1
    fi
  else
    echo "Compilateur C (`cc`) manquant sur ${OS}." >&2
    exit 1
  fi
fi

# Step C: python3 (local static server for `make serve`)
if command -v python3 >/dev/null 2>&1; then
  PY_VER="$(python3 --version 2>&1)"
  echo "[ok] ${PY_VER} ($(command -v python3))"
else
  PY_VER="absent"
  echo "[!] python3 non trouve (optionnel, requis uniquement pour \`make serve\`)."
fi

# Step D: Summary & optional verification
echo ""
echo "=== Resume de l'environnement ==="
echo "  rustc   : $(rustc --version)"
echo "  cargo   : $(cargo --version)"
echo "  targets : $(rustup target list --installed | tr '\n' ' ')"
echo "  cc      : $(cc --version | head -n 1)"
echo "  python3 : ${PY_VER}"

if [ "$DO_VERIFY" -eq 1 ]; then
  echo ""
  echo "[..] Verification complete (test, check, build wasm release)..."
  (
    cd "$REPO_ROOT"
    cargo test
    cargo check
    cargo build --target wasm32-unknown-unknown --release
  )
  echo "[ok] Verification terminee avec succes."
fi
