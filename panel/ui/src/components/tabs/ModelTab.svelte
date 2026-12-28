<script>
  import { Box, Sparkles } from '@lucide/svelte'
  import { app } from '../../lib/state.svelte.js'
  import { fmtBytes, quantFromName } from '../../lib/format.js'

  let model = $derived(app.selectedModel)
  let ctxLabel = $derived(model?.context_length
    ? (model.context_length >= 1048576
        ? (model.context_length / 1048576).toFixed(1) + 'M'
        : (model.context_length / 1024).toFixed(0) + 'K')
    : '—')
</script>

<div class="grid gap-4 sm:grid-cols-2">
  <div class="sm:col-span-2">
    <div class="field-label"><Box size={12} /> ไฟล์โมเดลที่เลือก (GGUF)</div>
    <input class="input font-mono !text-[11px]" readonly value={app.config.model} />
  </div>
  <div>
    <div class="field-label"><Sparkles size={12} /> mmproj (vision projector)</div>
    <select class="select" bind:value={app.config.mmproj} onchange={() => app.scheduleSave()}>
      {#each app.mmprojOptions as opt (opt.value)}
        <option value={opt.value}>{opt.label}</option>
      {/each}
    </select>
    <div class="hint">
      {#if model && !model.has_mmproj}
        โมเดลนี้ไม่มี mmproj — ใช้งานได้แบบ text-only (แนบรูปไม่ได้)
      {:else}
        ใช้แนบรูปได้ — เลือกไฟล์ mmproj ในโฟลเดอร์เดียวกับโมเดล
      {/if}
    </div>
  </div>
  <div>
    <div class="field-label">mmproj offload</div>
    <label class="flex cursor-pointer items-center gap-2 text-[12.5px] t-ink">
      <input type="checkbox" class="checkbox" bind:checked={app.config.mmproj_offload} onchange={() => app.scheduleSave()} />
      Offload mmproj ไป GPU (--mmproj-offload)
    </label>
    <div class="hint">ค่าเดิม: mmproj อยู่ CPU (--no-mmproj-offload) ประหยัด VRAM</div>
  </div>
  {#if model}
    <div class="card-soft sm:col-span-2 flex flex-wrap items-center gap-x-5 gap-y-1.5 px-3.5 py-2.5 text-[11.5px] t-muted">
      <span><span class="t-dim">โฟลเดอร์</span> <span class="font-mono t-ink">{model.folder}</span></span>
      <span><span class="t-dim">ขนาด</span> <span class="t-ink">{fmtBytes(model.size)}</span></span>
      <span><span class="t-dim">Quant</span> <span class="t-accent-strong">{quantFromName(model.name) || '—'}</span></span>
      <span><span class="t-dim">Arch</span> <span class="font-mono t-ink">{model.arch || '—'}</span></span>
      <span><span class="t-dim">Ctx (model)</span> <span class="font-mono t-ink">{ctxLabel}</span></span>
      <span><span class="t-dim">Vision</span> <span class={model.has_mmproj ? 't-ok' : 't-dim'}>{model.has_mmproj ? `${model.mmprojs?.length || 0} mmproj` : 'text-only'}</span></span>
      {#if model.split_total}
        <span><span class="t-dim">Split</span> <span class="t-ink">{model.split_total} shards</span></span>
      {/if}
      {#if model.suggested_draft}
        <span><span class="t-dim">Draft ที่แนะนำ</span> <span class="font-mono t-accent-strong">{model.suggested_draft.split('/').pop()}</span></span>
      {/if}
    </div>
  {/if}
</div>
