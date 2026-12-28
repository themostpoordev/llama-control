<script>
  import { CircleCheck, CloudDownload, Download, ExternalLink, LoaderCircle, X } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
  import { fmtDate } from '../lib/format.js'

  function patchClass(line) {
    if (line.startsWith('+') && !line.startsWith('+++')) return 'patch-add'
    if (line.startsWith('-') && !line.startsWith('---')) return 'patch-del'
    if (line.startsWith('@@')) return 'patch-hunk'
    if (line.startsWith('diff ') || line.startsWith('index ') || line.startsWith('+++') || line.startsWith('---')) return 'patch-meta'
    return ''
  }
</script>

<div class="modal-backdrop" onclick={(e) => { if (e.target === e.currentTarget) app.closeChanges() }}>
  <div class="modal" role="dialog" aria-modal="true" aria-label="รายละเอียดการอัปเดต">
    <div class="modal-head flex items-start justify-between gap-4">
      <div>
        <div class="flex items-center gap-2">
          <CloudDownload size={16} class="t-accent" />
          <h2 class="text-[15px] font-semibold t-ink">การอัปเดต llama.cpp</h2>
        </div>
        {#if app.changes && app.changes.local}
          <div class="mt-1.5 flex flex-wrap items-center gap-2 font-mono text-[11.5px] t-muted">
            <span class="t-dim">ปัจจุบัน</span><span class="tag tag-blue">{app.changes.local}</span>
            <span class="t-dim">→</span>
            <span class="t-dim">ล่าสุด</span><span class="tag tag-blue">{app.changes.remote}</span>
          </div>
        {/if}
      </div>
      <button class="btn btn-xs btn-ghost !p-1.5" onclick={() => app.closeChanges()} aria-label="ปิด"><X size={15} /></button>
    </div>

    <div class="modal-body">
      {#if app.changesLoading}
        <div class="flex items-center gap-2 py-10 t-muted"><LoaderCircle size={17} class="spin t-accent" /> กำลังโหลดรายละเอียดจาก GitHub...</div>
      {:else if app.changesError}
        <div class="rounded-lg border px-4 py-3 text-[12.5px] t-err" style="border-color:#442a2a;background:#1a1111">{app.changesError}</div>
      {:else if app.changes}
        {#if app.changes.up_to_date}
          <div class="flex items-center gap-2.5 rounded-lg border px-4 py-3 text-[12.5px] t-ok" style="border-color:#1f3a2a;background:#0f1a14">
            <CircleCheck size={16} /> llama.cpp ล่าสุดแล้ว (commit {app.changes.local}) — ไม่มี commit ใหม่
          </div>
          {#if app.changes.html_url}
            <div class="mt-4"><a class="link text-[12px]" href={app.changes.html_url} target="_blank" rel="noreferrer">ดู commit ล่าสุดบน GitHub ↗</a></div>
          {/if}
        {:else if app.changes.error && !app.changes.commits?.length}
          <div class="rounded-lg border px-4 py-3 text-[12.5px] t-err" style="border-color:#442a2a;background:#1a1111">{app.changes.error}</div>
          {#if app.changes.html_url}
            <div class="mt-4"><a class="link text-[12px]" href={app.changes.html_url} target="_blank" rel="noreferrer">เปิด diff บน GitHub ↗</a></div>
          {/if}
        {:else}
          <div class="flex flex-wrap items-center gap-x-5 gap-y-2 rounded-lg border border-line bg-bg px-4 py-3 text-[12px] t-muted">
            <span><strong class="font-mono t-ink">{app.changes.total_commits ?? app.changes.commits?.length ?? 0}</strong> commits</span>
            <span><strong class="font-mono t-ink">{app.changes.files?.length ?? 0}</strong> ไฟล์ (แสดงสูงสุด 40)</span>
            {#if app.changes.stats}
              <span><span class="font-mono t-ok">+{app.changes.stats.additions}</span> <span class="font-mono t-err">−{app.changes.stats.deletions}</span> บรรทัด</span>
            {/if}
            {#if app.changes.html_url}
              <a class="link ml-auto text-[12px]" href={app.changes.html_url} target="_blank" rel="noreferrer">เปิด diff ทั้งหมดบน GitHub ↗</a>
            {/if}
          </div>

          {#if app.changes.commits?.length}
            <h3 class="mt-5 mb-1 text-[11px] font-semibold uppercase tracking-[0.12em] t-muted">Commits ({app.changes.commits.length}{app.changes.total_commits > app.changes.commits.length ? ' แรกจาก ' + app.changes.total_commits : ''})</h3>
            <div>
              {#each app.changes.commits as c (c.sha)}
                <div class="commit-row">
                  <a class="font-mono text-[11px] t-accent-strong hover:underline" href={c.url} target="_blank" rel="noreferrer" title="เปิด commit บน GitHub">{c.short}</a>
                  <div class="min-w-0 flex-1">
                    <a class="text-[12.5px] font-medium t-ink hover:underline" href={c.url} target="_blank" rel="noreferrer">{c.subject}</a>
                    {#if c.body}<p class="mt-1 whitespace-pre-wrap break-words text-[11px] t-muted">{c.body}</p>{/if}
                    <div class="mt-1 text-[10.5px] t-dim">{c.author} · {fmtDate(c.date)}</div>
                  </div>
                </div>
              {/each}
            </div>
          {/if}

          {#if app.changes.files?.length}
            <h3 class="mt-5 mb-1 text-[11px] font-semibold uppercase tracking-[0.12em] t-muted">ไฟล์ที่เปลี่ยน ({app.changes.files.length})</h3>
            <div>
              {#each app.changes.files as f (f.filename)}
                <div class="file-row">
                  <button class="file-summary" onclick={() => app.togglePatch(f.filename)} title="คลิกเพื่อดู patch">
                    <span class="t-dim">{app.openPatch === f.filename ? '▾' : '▸'}</span>
                    <span class="min-w-0 flex-1 truncate t-ink">{f.filename}</span>
                    <span class="t-ok">+{f.additions}</span>
                    <span class="t-err">−{f.deletions}</span>
                    <span class="tag">{f.status}</span>
                  </button>
                  {#if app.openPatch === f.filename}
                    <div class="pb-3">
                      {#if f.patch}
                        <pre class="patch-pre">{#each (f.patch || '').split('\n') as line}<span class={patchClass(line)}>{line}{'\n'}</span>{/each}</pre>
                        {#if f.truncated}<div class="text-[10.5px] t-dim">patch ถูกตัด — ดูเต็มบน GitHub</div>{/if}
                      {:else}
                        <div class="text-[11.5px] t-dim">ไม่มี patch (ไฟล์ binary หรือใหญ่เกินไป) — ดูบน GitHub</div>
                      {/if}
                    </div>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      {/if}
    </div>

    <div class="modal-foot">
      {#if app.changes && app.changes.html_url}
        <a class="btn btn-xs mr-auto" href={app.changes.html_url} target="_blank" rel="noreferrer"><ExternalLink size={12} /> เปิดบน GitHub</a>
      {/if}
      <button class="btn" onclick={() => app.closeChanges()}>ปิด</button>
      {#if app.updateAvailable && !app.busyUpdate}
        <button class="btn btn-amber" onclick={() => app.confirmUpdate()}><Download size={13} /> อัปเดตตอนนี้</button>
      {:else if app.busyUpdate}
        <button class="btn btn-amber" disabled><LoaderCircle size={13} class="spin" /> กำลังอัปเดต...</button>
      {/if}
    </div>
  </div>
</div>
