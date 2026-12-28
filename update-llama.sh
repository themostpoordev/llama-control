#!/usr/bin/env bash
# Update/rebuild tuned llama.cpp for RTX 3060 (sm_86) + i5-12400F (AVX2/FMA/AVX-VNNI).
# Downloads CUDA toolkit + CCCL + CMake + latest llama.cpp into a temp dir,
# builds llama-server/llama-cli/llama-bench, installs to bin/ + runtime/, then removes temp.
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TMP="$(mktemp -d "$DIR/.update-tmp.XXXXXX")"
cleanup() { rm -rf "$TMP"; }
trap cleanup EXIT

CUDA_URL="https://geo.mirror.pkgbuild.com/extra/os/x86_64/cuda-13.5.1-1-x86_64.pkg.tar.zst"
CCCL_URL="https://geo.mirror.pkgbuild.com/extra/os/x86_64/cccl-3.6.1-1-any.pkg.tar.zst"
CMAKE_URL="https://github.com/Kitware/CMake/releases/download/v4.5.2/cmake-4.5.2-linux-x86_64.tar.gz"
LLAMA_REPO="https://github.com/ggml-org/llama.cpp.git"

echo "[1/6] Downloading toolchain + source metadata..."
mkdir -p "$TMP/dl" "$TMP/tools/cmake" "$TMP/cuda-tree" "$TMP/cccl-tree"
curl -L --fail -C - -o "$TMP/dl/cuda.pkg.tar.zst" "$CUDA_URL"
curl -L --fail -C - -o "$TMP/dl/cccl.pkg.tar.zst" "$CCCL_URL"
curl -L --fail -C - -o "$TMP/dl/cmake.tar.gz" "$CMAKE_URL"

echo "[2/6] Extracting toolchain..."
tar -xzf "$TMP/dl/cmake.tar.gz" -C "$TMP/tools/cmake" --strip-components=1
bsdtar -xf "$TMP/dl/cuda.pkg.tar.zst" -C "$TMP/cuda-tree"
bsdtar -xf "$TMP/dl/cccl.pkg.tar.zst" -C "$TMP/cccl-tree"
# Arch cuda package symlinks include/cccl -> /usr/include/cccl; replace with extracted headers
rm -f "$TMP/cuda-tree/opt/cuda/targets/x86_64-linux/include/cccl"
mv "$TMP/cccl-tree/usr/include/cccl" "$TMP/cuda-tree/opt/cuda/targets/x86_64-linux/include/cccl"

echo "[3/6] Cloning llama.cpp (latest master)..."
git clone --depth 1 "$LLAMA_REPO" "$TMP/src" >/dev/null 2>&1
git -C "$TMP/src" log -1 --format='commit %h %ci %s'

echo "[4/6] Configuring..."
export PATH="$TMP/tools/cmake/bin:$TMP/cuda-tree/opt/cuda/bin:$PATH"
export LD_LIBRARY_PATH="$TMP/cuda-tree/opt/cuda/lib:${LD_LIBRARY_PATH:-}"
CUDA_ROOT="$TMP/cuda-tree/opt/cuda"
cmake -S "$TMP/src" -B "$TMP/build" -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_CUDA_COMPILER="$CUDA_ROOT/bin/nvcc" \
  -DCUDAToolkit_ROOT="$CUDA_ROOT" \
  -DCMAKE_CUDA_ARCHITECTURES=86-real \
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
  echo "UPDATE_PREP_ONLY=1 -> configure OK, skipping build"; exit 0
fi

echo "[5/6] Building (takes ~15-20 min)..."
cmake --build "$TMP/build" --target llama-server llama-cli llama-bench -j 6

echo "[6/6] Installing to $DIR..."
if pgrep -f "$DIR/bin/llama-server" >/dev/null 2>&1; then
  echo "Stopping running server before install..."
  pkill -f "$DIR/bin/llama-server" 2>/dev/null || true
  sleep 2
fi
mkdir -p "$DIR/bin" "$DIR/runtime"
cp -f "$TMP/build/bin/llama-server" "$TMP/build/bin/llama-cli" "$TMP/build/bin/llama-bench" "$DIR/bin/"
cp -af "$CUDA_ROOT"/lib/libcudart.so.13* "$CUDA_ROOT"/lib/libcublas.so.13* "$CUDA_ROOT"/lib/libcublasLt.so.13* "$DIR/runtime/"
LD_LIBRARY_PATH="$DIR/runtime" "$DIR/bin/llama-server" --version

echo "Update done. Restart with: cd $DIR && fish run-muse.fish"
