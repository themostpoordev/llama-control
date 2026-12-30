#!/usr/bin/env bash
# Update/rebuild tuned llama.cpp (default sm_86 + AVX2/FMA/AVX-VNNI).
# Verifies SHA256 of downloaded toolchains, backs up old binaries, supports
# pinning LLAMA_CPP_COMMIT and --rollback.
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BACKUP_ROOT="$DIR/backup/engine-bin"

CUDA_URL="${CUDA_URL:-https://geo.mirror.pkgbuild.com/extra/os/x86_64/cuda-13.5.1-1-x86_64.pkg.tar.zst}"
CUDA_SHA256="6308236556b655c4f6e66f5fdadc3cc015e5644b21da37e9b75eb00856a43bc3"
CCCL_URL="${CCCL_URL:-https://geo.mirror.pkgbuild.com/extra/os/x86_64/cccl-3.6.1-1-any.pkg.tar.zst}"
CCCL_SHA256="f98c7c4296ca3b19ae2f882d09fdd3bf7c3248c2e32aab39012205f780efc8e8"
CMAKE_URL="${CMAKE_URL:-https://github.com/Kitware/CMake/releases/download/v4.5.2/cmake-4.5.2-linux-x86_64.tar.gz}"
CMAKE_SHA256="0a00a79ae6bf9f829d9b88a9b1a770db7a5d6fc188cc18cdec698916ec9c257a"
LLAMA_REPO="${LLAMA_REPO:-https://github.com/ggml-org/llama.cpp.git}"
LLAMA_CPP_COMMIT="${LLAMA_CPP_COMMIT:-master}"
CUDA_ARCH="${LLAMA_CUDA_ARCH:-86-real}"
ENGINE_TOOLS="llama-server llama-cli llama-bench llama-tokenize llama-imatrix llama-quantize llama-perplexity llama-export-lora llama-gguf-split"
# Also pick up any extra llama-* engine tools already installed in bin/.
for f in "$DIR"/bin/llama-*; do
  [ -f "$f" ] || continue
  n="$(basename "$f")"
  [ "$n" = "llama-panel" ] && continue
  case " $ENGINE_TOOLS " in *" $n "*) ;; *) ENGINE_TOOLS="$ENGINE_TOOLS $n" ;; esac
done
CONVERT_FILES="convert_hf_to_gguf.py convert_lora_to_gguf.py"
CONVERT_DIRS="gguf-py conversion"

verify_sha256() {
  local file="$1" want="$2"
  printf '%s  %s\n' "$want" "$file" | sha256sum -c - >/dev/null 2>&1 || {
    echo "Checksum mismatch for $file" >&2
    exit 1
  }
  echo "  checksum ok: $(basename "$file")"
}

stop_server() {
  local target pid exe
  target="$(readlink -f "$DIR/bin/llama-server" 2>/dev/null || echo "$DIR/bin/llama-server")"
  for pid in $(ls /proc 2>/dev/null | grep -E '^[0-9]+$'); do
    [ "$pid" = "$$" ] && continue
    exe="$(readlink -f "/proc/$pid/exe" 2>/dev/null || true)"
    if [ "$exe" = "$target" ]; then
      kill -TERM "$pid" 2>/dev/null || true
    fi
  done
  sleep 1
}

restore_binaries() {
  local bdir="$1" tool
  mkdir -p "$DIR/bin"
  for tool in $ENGINE_TOOLS; do
    if [ -f "$bdir/$tool" ]; then
      cp -f "$bdir/$tool" "$DIR/bin/$tool"
    else
      rm -f "$DIR/bin/$tool"
    fi
  done
  if [ -d "$bdir/converters" ]; then
    rm -rf "$DIR/converters"
    cp -a "$bdir/converters" "$DIR/converters"
  fi
}

rollback() {
  local latest
  latest="$(ls -1dt "$BACKUP_ROOT"/*/ 2>/dev/null | head -1 || true)"
  if [ -z "$latest" ] || [ ! -f "$latest/llama-server" ]; then
    echo "No engine backup found under $BACKUP_ROOT" >&2
    exit 1
  fi
  echo "Restoring engine binaries from $latest"
  stop_server
  restore_binaries "$latest"
  LD_LIBRARY_PATH="$DIR/runtime" "$DIR/bin/llama-server" --version
  echo "Rollback done."
  exit 0
}

if [ "${1:-}" = "--rollback" ] || [ "${1:-}" = "rollback" ]; then
  rollback
fi
if [ $# -gt 0 ]; then
  echo "Usage: $0 [--rollback]" >&2
  exit 2
fi

TMP="$(mktemp -d "$DIR/.update-tmp.XXXXXX")"
cleanup() { rm -rf "$TMP"; }
trap cleanup EXIT

echo "[1/8] Downloading toolchain + source metadata..."
mkdir -p "$TMP/dl" "$TMP/tools/cmake" "$TMP/cuda-tree" "$TMP/cccl-tree"
curl -L --fail -o "$TMP/dl/cuda.pkg.tar.zst" "$CUDA_URL"
curl -L --fail -o "$TMP/dl/cccl.pkg.tar.zst" "$CCCL_URL"
curl -L --fail -o "$TMP/dl/cmake.tar.gz" "$CMAKE_URL"
verify_sha256 "$TMP/dl/cuda.pkg.tar.zst" "$CUDA_SHA256"
verify_sha256 "$TMP/dl/cccl.pkg.tar.zst" "$CCCL_SHA256"
verify_sha256 "$TMP/dl/cmake.tar.gz" "$CMAKE_SHA256"

echo "[2/8] Extracting toolchain..."
tar -xzf "$TMP/dl/cmake.tar.gz" -C "$TMP/tools/cmake" --strip-components=1
bsdtar -xf "$TMP/dl/cuda.pkg.tar.zst" -C "$TMP/cuda-tree"
bsdtar -xf "$TMP/dl/cccl.pkg.tar.zst" -C "$TMP/cccl-tree"
# Arch cuda package symlinks include/cccl -> /usr/include/cccl; replace with extracted headers
rm -f "$TMP/cuda-tree/opt/cuda/targets/x86_64-linux/include/cccl"
mv "$TMP/cccl-tree/usr/include/cccl" "$TMP/cuda-tree/opt/cuda/targets/x86_64-linux/include/cccl"

echo "[3/8] Cloning llama.cpp ($LLAMA_CPP_COMMIT)..."
if [ "$LLAMA_CPP_COMMIT" = "master" ]; then
  git clone --depth 1 "$LLAMA_REPO" "$TMP/src" >/dev/null 2>&1
else
  git init -q "$TMP/src"
  git -C "$TMP/src" remote add origin "$LLAMA_REPO"
  git -C "$TMP/src" fetch --depth 1 origin "$LLAMA_CPP_COMMIT" >/dev/null 2>&1
  git -C "$TMP/src" checkout --detach FETCH_HEAD >/dev/null 2>&1
fi
git -C "$TMP/src" log -1 --format='commit %h %ci %s'

echo "[4/8] Configuring..."
export PATH="$TMP/tools/cmake/bin:$TMP/cuda-tree/opt/cuda/bin:$PATH"
export LD_LIBRARY_PATH="$TMP/cuda-tree/opt/cuda/lib:${LD_LIBRARY_PATH:-}"
CUDA_ROOT="$TMP/cuda-tree/opt/cuda"
cmake -S "$TMP/src" -B "$TMP/build" -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_CUDA_COMPILER="$CUDA_ROOT/bin/nvcc" \
  -DCUDAToolkit_ROOT="$CUDA_ROOT" \
  -DCMAKE_CUDA_ARCHITECTURES="$CUDA_ARCH" \
  -DBUILD_SHARED_LIBS=OFF \
  -DGGML_CUDA=ON \
  -DGGML_NATIVE=ON \
  -DGGML_CUDA_FA_QUANTS=all \
  -DGGML_CUDA_NCCL=OFF \
  -DGGML_CUDA_GRAPHS=ON \
  -DGGML_OPENMP=ON \
  -DLLAMA_BUILD_SERVER=ON \
  -DLLAMA_BUILD_TOOLS=ON \
  -DLLAMA_BUILD_TESTS=OFF \
  -DLLAMA_BUILD_EXAMPLES=OFF \
  -DLLAMA_BUILD_APP=OFF \
  -DLLAMA_BUILD_UI=ON \
  -DLLAMA_USE_PREBUILT_UI=ON \
  -DLLAMA_CURL=OFF \
  -DLLAMA_OPENSSL=OFF

if [ "${UPDATE_PREP_ONLY:-0}" = "1" ]; then
  echo "UPDATE_PREP_ONLY=1 -> configure OK, skipping build"
  exit 0
fi

echo "[5/8] Building (takes ~15-20 min)..."
cmake --build "$TMP/build" --target $ENGINE_TOOLS -j 6

echo "[6/8] Verifying build output before install..."
for tool in $ENGINE_TOOLS; do
  [ -x "$TMP/build/bin/$tool" ] || { echo "Missing built tool: $tool" >&2; exit 1; }
done
for tool in $ENGINE_TOOLS; do
  echo "  tool ready: $tool"
done
for f in $CONVERT_FILES; do
  [ -f "$TMP/src/$f" ] || { echo "Missing converter: $f" >&2; exit 1; }
done
for d in $CONVERT_DIRS; do
  [ -d "$TMP/src/$d" ] || { echo "Missing converter package: $d" >&2; exit 1; }
done
rm -rf "$TMP/converters-stage"
mkdir -p "$TMP/converters-stage"
for f in $CONVERT_FILES; do cp -af "$TMP/src/$f" "$TMP/converters-stage/"; done
for d in $CONVERT_DIRS; do cp -a "$TMP/src/$d" "$TMP/converters-stage/"; done

echo "[7/8] Backing up current binaries..."
mkdir -p "$DIR/bin" "$DIR/runtime" "$BACKUP_ROOT"
backup_dir=""
if [ -x "$DIR/bin/llama-server" ]; then
  cur_commit="$(LD_LIBRARY_PATH="$DIR/runtime" "$DIR/bin/llama-server" --version 2>&1 | sed -n 's/.*commit \([0-9a-f]\{7,\}\).*/\1/p' | head -1 || true)"
  stamp="$(date +%Y%m%d-%H%M%S)"
  backup_dir="$BACKUP_ROOT/${stamp}-${cur_commit:-unknown}"
  mkdir -p "$backup_dir"
  for tool in $ENGINE_TOOLS; do
    if [ -f "$DIR/bin/$tool" ]; then
      cp -f "$DIR/bin/$tool" "$backup_dir/"
      echo "  backed up: $tool"
    fi
  done
  if [ -d "$DIR/converters" ]; then cp -a "$DIR/converters" "$backup_dir/converters"; fi
  echo "Previous engine saved to $backup_dir"
fi

echo "[8/8] Installing new engine to $DIR..."
stop_server
for tool in $ENGINE_TOOLS; do
  echo "  installing: $tool"
  cp -f "$TMP/build/bin/$tool" "$DIR/bin/$tool"
done
rm -rf "$DIR/converters"
cp -a "$TMP/converters-stage" "$DIR/converters"
cp -af "$CUDA_ROOT"/lib/libcudart.so.13* "$CUDA_ROOT"/lib/libcublas.so.13* "$CUDA_ROOT"/lib/libcublasLt.so.13* "$DIR/runtime/"
if ! LD_LIBRARY_PATH="$DIR/runtime" "$DIR/bin/llama-server" --version; then
  echo "New engine failed verification." >&2
  if [ -n "$backup_dir" ]; then
    echo "Restoring previous engine from $backup_dir" >&2
    restore_binaries "$backup_dir"
  fi
  exit 1
fi
for tool in $ENGINE_TOOLS; do
  [ -x "$DIR/bin/$tool" ] || {
    echo "Missing $tool after update." >&2
    if [ -n "$backup_dir" ]; then restore_binaries "$backup_dir"; fi
    exit 1
  }
done
for tool in $ENGINE_TOOLS; do
  echo "  verified: $tool"
done
for f in $CONVERT_FILES; do
  [ -f "$DIR/converters/$f" ] || { echo "Missing converter after update: $f" >&2; exit 1; }
done
for d in $CONVERT_DIRS; do
  [ -d "$DIR/converters/$d" ] || { echo "Missing converter package after update: $d" >&2; exit 1; }
done

# Keep the three newest binary backups.
ls -1dt "$BACKUP_ROOT"/*/ 2>/dev/null | tail -n +4 | xargs -r rm -rf

echo "Installed engine tools: $ENGINE_TOOLS"
echo "Update done. Restart with: cd $DIR && fish run-muse.fish"
