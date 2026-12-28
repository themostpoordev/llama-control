#!/usr/bin/env fish
# Tuned llama.cpp engine for Muse-Glimmer 1.5 30B Uncensored
# Hardware: RTX 3060 12GB (sm_86) + Intel i5-12400F (AVX2 / FMA / AVX-VNNI)
# Build: CUDA 13.5, CMAKE_CUDA_ARCHITECTURES=86-real, GGML_NATIVE=ON, GGML_CUDA_FA_QUANTS=all

set -l DIR (dirname (realpath (status filename)))
set -l BIN $DIR/bin/llama-server
set -gx LD_LIBRARY_PATH $DIR/runtime $LD_LIBRARY_PATH
set -gx GGML_CUDA_ENABLE_UNIFIED_MEMORY 1
set -l MODEL $DIR/../models/AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF/Muse-Glimmer-1.5-30B-Uncensored-RCO-8700M-IQ2_XXS_RM.gguf
set -l MMPROJ $DIR/../models/AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF/mmproj-Muse-Glimmer-1.5-30B-Uncensored-BF16.gguf
set -l DRAFT $DIR/models/DFlash2-Muse-Glimmer-1.5-30B-LowVRAM-L3.gguf

exec $BIN \
    --model $MODEL \
    --mmproj $MMPROJ \
    --no-mmproj-offload \
    --gpu-layers 99 \
    --ctx-size 131072 \
    --kv-unified \
    --flash-attn on \
    --cache-type-k f16 \
    --cache-type-v f16 \
    --threads 8 \
    --batch-size 256 \
    --ubatch-size 128 \
    --parallel 1 \
    --spec-type draft-dflash \
    --spec-draft-model $DRAFT \
    --spec-draft-ngl 99 \
    --spec-draft-n-max 4 \
    --spec-draft-sampling probabilistic \
    --spec-draft-p-min 0 \
    --image-max-tokens 1024 \
    --chat-template-kwargs '{"reasoning_effort":"xhigh"}' \
    --reasoning-budget -1 \
    --temp 0.7 \
    --top-k 40 \
    --top-p 0.95 \
    --min-p 0 \
    --repeat-penalty 1.05 \
    --host 127.0.0.1 \
    --port 8080 \
    $argv
