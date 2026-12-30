<script>
  import { CircleCheck, CloudDownload, Download, ExternalLink, LoaderCircle, X } from '@lucide/svelte'
  import { app } from '../lib/state.svelte.js'
  import { fmtBytes, fmtDate } from '../lib/format.js'

  let readyCount = $derived((app.tools || []).filter((t) => t.ready).length)

  function patchClass(line) {
    if (line.startsWith('+') && !line.startsWith('+++')) return 'patch-add'
    if (line.startsWith('-') && !line.startsWith('---')) return 'patch-del'
    if (line.startsWith('@@')) return 'patch-hunk'
    if (line.startsWith('diff ') || line.startsWith('index ') || line.startsWith('+++') || line.startsWith('---')) return 'patch-meta'
    return ''
  }
</script>

<div class="modal-backdrop" onclick={(e) => { if (e.target === e.currentTarget) app.closeChanges() }}>
  <div class="modal" role="dialog" aria-modal="true" aria-label="llama.cpp update details">
    <div class="modal-head flex items-start justify-between gap-4">
      <div>
        <div class="flex items-center gap-2">
          <CloudDownload size={16} class="t-accent" />
          <h2 class="text-[15px] font-semibold t-ink">llama.cpp update</h2>
        </div>
        {#if app.changes && app.changes.local}
          <div class="mt-1.5 flex flex-wrap items-center gap-2 font-mono text-[11.5px] t-muted">
            <span class="t-dim">Current</span><span class="tag tag-blue">{app.changes.local}</span>
            <span class="t-dim">to</span>
            <span class="t-dim">Latest</span><span class="tag tag-blue">{app.changes.remote}</span>
          </div>
        {/if}
      </div>
      <button class="btn btn-xs btn-ghost !p-1.5" onclick={() => app.closeChanges()} aria-label="Close"><X size={15} /></button>
    </div>

    <div class="modal-body">
      {#if app.changesLoading}
        <div class="flex items-center gap-2 py-10 t-muted"><LoaderCircle size={17} class="spin t-accent" /> Loading details from GitHub...</div>
      {:else if app.changesError}
        <div class="rounded-lg border px-4 py-3 text-[12.5px] t-err" style="border-color:#442a2a;background:#1a1111">{app.changesError}</div>
      {:else if app.changes}
        {#if app.changes.up_to_date}
          <div class="flex items-center gap-2.5 rounded-lg border px-4 py-3 text-[12.5px] t-ok" style="border-color:#1f3a2a;background:#0f1a14">
            <CircleCheck size={16} /> llama.cpp is up to date at commit {app.changes.local}. No new commits.
          </div>
          {#if app.changes.html_url}
            <div class="mt-4"><a class="link text-[12px]" href={app.changes.html_url} target="_blank" rel="noreferrer">Latest commits on GitHub</a></div>
          {/if}
        {:else if app.changes.error && !app.changes.commits?.length}
          <div class="rounded-lg border px-4 py-3 text-[12.5px] t-err" style="border-color:#442a2a;background:#1a1111">{app.changes.error}</div>
          {#if app.changes.html_url}
            <div class="mt-4"><a class="link text-[12px]" href={app.changes.html_url} target="_blank" rel="noreferrer">Open diff on GitHub</a></div>
          {/if}
        {:else}
          <div class="flex flex-wrap items-center gap-x-5 gap-y-2 rounded-lg border border-line bg-bg px-4 py-3 text-[12px] t-muted">
            <span><strong class="font-mono t-ink">{app.changes.total_commits ?? app.changes.commits?.length ?? 0}</strong> commits</span>
            <span><strong class="font-mono t-ink">{app.changes.files?.length ?? 0}</strong> files shown, up to 40</span>
            {#if app.changes.stats}
              <span><span class="font-mono t-ok">+{app.changes.stats.additions}</span> <span class="font-mono t-err">-{app.changes.stats.deletions}</span> lines</span>
            {/if}
            {#if app.changes.html_url}
              <a class="link ml-auto text-[12px]" href={app.changes.html_url} target="_blank" rel="noreferrer">Open full diff on GitHub</a>
            {/if}
          </div>

          {#if app.changes.commits?.length}
            <h3 class="mt-5 mb-1 text-[11px] font-semibold uppercase tracking-[0.12em] t-muted">Commits {app.changes.commits.length}{app.changes.total_commits > app.changes.commits.length ? ' of ' + app.changes.total_commits : ''}</h3>
            <div>
              {#each app.changes.commits as c (c.sha)}
                <div class="commit-row">
                  <a class="font-mono text-[11px] t-accent-strong hover:underline" href={c.url} target="_blank" rel="noreferrer" title="Open commit on GitHub">{c.short}</a>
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
            <h3 class="mt-5 mb-1 text-[11px] font-semibold uppercase tracking-[0.12em] t-muted">Changed files {app.changes.files.length}</h3>
            <div>
              {#each app.changes.files as f (f.filename)}
                <div class="file-row">
                  <button class="file-summary" onclick={() => app.togglePatch(f.filename)} title="Show or hide patch">
                    <span class="t-dim">{app.openPatch === f.filename ? '▾' : '▸'}</span>
                    <span class="min-w-0 flex-1 truncate t-ink">{f.filename}</span>
                    <span class="t-ok">+{f.additions}</span>
                    <span class="t-err">-{f.deletions}</span>
                    <span class="tag">{f.status}</span>
                  </button>
                  {#if app.openPatch === f.filename}
                    <div class="pb-3">
                      {#if f.patch}
                        <pre class="patch-pre">{#each (f.patch || '').split('\n') as line}<span class={patchClass(line)}>{line}{'\n'}</span>{/each}</pre>
                        {#if f.truncated}<div class="text-[10.5px] t-dim">Patch was shortened. Open the full diff on GitHub.</div>{/if}
                      {:else}
                        <div class="text-[11.5px] t-dim">No patch for this file. It may be binary or too large. Open it on GitHub.</div>
                      {/if}
                    </div>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      {/if}

      <div class="mt-5 border-t border-line pt-4">
        <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
          <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] t-muted">Engine tools {readyCount}/{app.tools.length || 9}</h3>
          <span class="text-[10.5px] t-dim">{app.toolsLoading ? 'Refreshing...' : 'Checked from bin/ · update.log lists each tool'}</span>
        </div>
        {#if app.toolsMissing?.length}
          <div class="mb-2.5 rounded-lg border px-3 py-2 text-[11.5px] t-warn" style="border-color:#4a3f22;background:#1a160f">
            Missing: <span class="font-mono">{app.toolsMissing.join(', ')}</span>. Press Update now to rebuild all tools.
          </div>
        {/if}
        <div class="grid gap-1.5 sm:grid-cols-2 lg:grid-cols-3">
          {#each app.tools as t (t.name)}
            <div class="flex items-center justify-between gap-2 rounded-[8px] border border-line bg-bg px-2.5 py-1.5">
              <div class="min-w-0">
                <div class="truncate font-mono text-[11.5px] t-ink">{t.name}</div>
                <div class="text-[10.5px] t-dim">{t.exists ? `${fmtBytes(t.size)}${t.modified ? ' · ' + fmtDate(new Date(t.modified * 1000).toISOString()) : ''}` : 'not installed'}</div>
              </div>
              <span class="tag {t.ready ? 'tag-green' : 'tag-dim'}">{t.ready ? 'ready' : 'missing'}</span>
            </div>
          {:else}
            <div class="col-span-full text-[11.5px] t-dim">{app.toolsLoading ? 'Loading tools...' : 'Tool status unavailable.'}</div>
          {/each}
        </div>
      </div>
    </div>

    <div class="modal-foot">
      {#if app.changes && app.changes.html_url}
        <a class="btn btn-xs mr-auto" href={app.changes.html_url} target="_blank" rel="noreferrer"><ExternalLink size={12} /> Open on GitHub</a>
      {/if}
      <button class="btn" onclick={() => app.closeChanges()}>Close</button>
      {#if app.updateAvailable && !app.busyUpdate}
        <button class="btn btn-amber" onclick={() => app.confirmUpdate()}><Download size={13} /> Update now</button>
      {:else if app.busyUpdate}
        <button class="btn btn-amber" disabled><LoaderCircle size={13} class="spin" /> Updating...</button>
      {/if}
    </div>
  </div>
</div>
