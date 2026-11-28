<script lang="ts">
  import { page } from '$app/state'
  import { goto } from '$app/navigation'
  import { selectedGame } from '#lib/stores/game'
  import { api, type CharmView, type Skill, type HunterCharmView } from '#lib/api'
  import { normKey } from '#lib/utils/norm'
  import Card from '#lib/components/ui/card.svelte'
  import Badge from '#lib/components/ui/badge.svelte'
  import FilterChip from '#lib/components/ui/filter-chip.svelte'
  import Skeleton from '#lib/components/ui/skeleton.svelte'
  import EmptyState from '#lib/components/ui/empty-state.svelte'
  import SearchField from '#lib/components/ui/search-field.svelte'
  import ItemIcon from '#lib/components/item-icon.svelte'
  import { ChevronDown } from '@lucide/svelte'
  import { skillCharmColor, charmIconUrl } from '#lib/utils/mh'
  import { createQuery } from '@tanstack/svelte-query'
  import { dbCache, dbRetry, dbRetryDelay, dbErrorText } from '#lib/query'

  const game = $derived($selectedGame)
  const dbId = $derived(game?.dbId)
  const isMhw = $derived(game?.id === 'mhw')
  const isMhwilds = $derived(game?.id === 'mhwilds')
  // Sidebar hides Charms for mh2g (0 charm rows upstream); direct URL still
  // lands here, so guard with an honest N/A explainer instead of an empty list.
  const isMh2g = $derived(game?.id === 'mh2g')

  const ROMAN = ['', 'I', 'II', 'III', 'IV', 'V']
  const familyStem = (name: string) => name.replace(/\s+(I{1,3}|IV|V)$/, '')

  // Collapsed families (weapons-style trees). Empty = all expanded.
  let collapsed = $state(new Set<string>())
  function toggleFam(stem: string) {
    const next = new Set(collapsed)
    if (next.has(stem)) next.delete(stem)
    else next.add(stem)
    collapsed = next
  }

  function openCharm(id: number) {
    if (!game) return
    goto(`/${game.id}/charms/${id}`)
  }

  const skillsQuery = createQuery(() => ({
    queryKey: ['skills', dbId ?? 0],
    queryFn: () => api.getSkills(dbId!),
    enabled: dbId != null,
    ...dbCache,
    retry: dbRetry,
    retryDelay: dbRetryDelay,
  }))
  const skills = $derived<Skill[]>(skillsQuery.data ?? [])

  const initialSkill = $derived.by(() => {
    const raw = page.url.searchParams.get('skill')
    const id = raw == null ? NaN : Number(raw)
    return Number.isFinite(id) ? id : null
  })

  let skillId = $state<number | null>(null)
  let minPoints = $state(10)
  let searchTerm = $state('')
  let typeFilter = $state<string>('all')

  $effect(() => {
    if (skillId == null && initialSkill != null) skillId = initialSkill
  })

  const charmsQuery = createQuery(() => ({
    queryKey: ['charms', dbId ?? 0, skillId, minPoints],
    queryFn: () => api.getCharms(dbId!, skillId, minPoints),
    enabled: dbId != null && skillId != null,
    ...dbCache,
    retry: dbRetry,
    retryDelay: dbRetryDelay,
  }))
  const charms = $derived<CharmView[]>(charmsQuery.data ?? [])
  const loading = $derived(charmsQuery.isPending)
  const error = $derived(
    dbErrorText(charmsQuery.isPending, charmsQuery.failureCount, charmsQuery.error),
  )

  const types = $derived(['all', ...Array.from(new Set(charms.map((c) => c.charm_type))).sort()])
  const q = $derived(normKey(searchTerm.trim()))
  const filtered = $derived(
    charms.filter((c) => {
      if (typeFilter !== 'all' && c.charm_type !== typeFilter) return false
      if (q && !normKey(c.skills.map((s) => s.skill_name).join(' ')).includes(q)) return false
      return true
    }),
  )

  // MHW hunter charms rank tree (I->V + craft materials)
  const hunterQuery = createQuery(() => ({
    queryKey: ['hunter-charms', dbId ?? 0],
    queryFn: () => api.getHunterCharms(dbId!),
    enabled: dbId != null && isMhw,
    ...dbCache,
    retry: dbRetry,
    retryDelay: dbRetryDelay,
  }))
  const hunterCharms = $derived<HunterCharmView[]>(hunterQuery.data ?? [])
  const hunterLoading = $derived(hunterQuery.isPending)
  const hunterError = $derived(
    dbErrorText(hunterQuery.isPending, hunterQuery.failureCount, hunterQuery.error),
  )
  let hunterLevel = $state<number | null>(null)
  let hunterSkill = $state('')
  let hunterSearch = $state('')
  const hq = $derived(normKey(hunterSearch.trim()))

  const hunterSkills = $derived(
    Array.from(
      new Set(
        hunterCharms.flatMap((c) =>
          [c.skill1_name, c.skill2_name].filter((s): s is string => s != null),
        ),
      ),
    ).sort(),
  )
  const hunterFiltered = $derived(
    hunterCharms.filter((c) => {
      if (hunterLevel != null && c.charm_level !== hunterLevel) return false
      if (hunterSkill && c.skill1_name !== hunterSkill && c.skill2_name !== hunterSkill)
        return false
      if (hq && !normKey([c.name, c.skill1_name ?? '', c.skill2_name ?? ''].join(' ')).includes(hq))
        return false
      return true
    }),
  )
  // Group into upgrade families (roots first, ranks ascending)
  const hunterFamilies = $derived.by(() => {
    const byPrev = new Map<number, HunterCharmView[]>()
    for (const c of hunterFiltered) {
      if (c.previous_id != null) {
        const arr = byPrev.get(c.previous_id) ?? []
        arr.push(c)
        byPrev.set(c.previous_id, arr)
      }
    }
    const ids = new Set(hunterFiltered.map((c) => c.id))
    const roots = hunterFiltered
      .filter((c) => c.previous_id == null || !ids.has(c.previous_id))
      .sort((a, b) => a.name.localeCompare(b.name))
    return roots.map((root) => {
      const chain = [root]
      let cur = root
      for (;;) {
        const next = (byPrev.get(cur.id) ?? []).sort((a, b) => a.charm_level - b.charm_level)[0]
        if (!next || chain.some((m) => m.id === next.id)) break
        chain.push(next)
        cur = next
      }
      return { stem: familyStem(root.name), chain }
    })
  })

  // Wilds talismans: one row per skill (no rank chains, no forge costs
  // upstream). One single-node family per charm, MHW-style cards.
  const wildsQuery = createQuery(() => ({
    queryKey: ['charms-wilds', dbId ?? 0],
    queryFn: () => api.getCharms(dbId!, null, null),
    enabled: dbId != null && isMhwilds,
    ...dbCache,
    retry: dbRetry,
    retryDelay: dbRetryDelay,
  }))
  const wildsCharms = $derived<CharmView[]>(wildsQuery.data ?? [])
  const wildsLoading = $derived(wildsQuery.isPending)
  const wildsError = $derived(
    dbErrorText(wildsQuery.isPending, wildsQuery.failureCount, wildsQuery.error),
  )
  let wildsSkill = $state('')
  let wildsSearch = $state('')
  const wq = $derived(normKey(wildsSearch.trim()))
  const wildsSkills = $derived(
    Array.from(new Set(wildsCharms.flatMap((c) => c.skills.map((s) => s.skill_name)))).sort(),
  )
  const wildsFamilies = $derived.by(() => {
    const rows = wildsCharms.filter((c) => {
      if (wildsSkill && !c.skills.some((s) => s.skill_name === wildsSkill)) return false
      if (
        wq &&
        !normKey([c.charm_type, ...c.skills.map((s) => s.skill_name)].join(' ')).includes(wq)
      )
        return false
      return true
    })
    return rows
      .map((c) => {
        const sk = c.skills[0]
        const color = skillCharmColor(sk?.skill_name)
        return {
          stem: sk?.skill_name ?? c.charm_type,
          color,
          url: charmIconUrl(color),
          points: sk?.points ?? 0,
          chain: [c],
        }
      })
      .sort((a, b) => a.stem.localeCompare(b.stem))
  })
</script>

<div class="max-w-6xl mx-auto">
  <div class="mb-4">
    <h1 class="text-2xl font-bold" style="color: var(--theme-text-accent);">Charms</h1>
    <p class="text-sm text-[var(--theme-text-muted)]">
      {#if isMhw}
        Hunter charm rank tree — forge and upgrade from I to V. Open a charm for materials.
      {:else if isMhwilds}
        Wilds talismans — one per skill with max level known. No rank trees or forge costs upstream.
      {:else if game?.id === 'mhr'}
        Max roll per skill pair across Anima / Rebirth / Reincarnation / Wisp-of-Mystery — pick a
        skill to see matching talismans. Sunbreak Eve / Haze methods are not in the upstream CSV.
      {:else}
        Excavated charm rolls — pick a skill to see matching charms.
      {/if}
    </p>
  </div>

  {#if isMh2g}
    <EmptyState
      title="Charms not available for MH2G"
      hint="Freedom Unite has no charm/talisman system upstream — charms cover MHP3rd excavated, MHR talismans, MHW hunter charms and Wilds talismans."
    />
  {:else if isMhw}
    <Card class="mb-4 p-4">
      <div class="flex flex-wrap items-end gap-3">
        <label class="flex min-w-52 flex-1 flex-col gap-1 text-xs text-gray-400">
          Skill
          <select
            class="rounded-md border border-gray-700 bg-gray-900 px-2 py-2 text-sm text-gray-100"
            value={hunterSkill}
            onchange={(e) => {
              hunterSkill = (e.target as HTMLSelectElement).value
            }}
          >
            <option value="">All skills</option>
            {#each hunterSkills as s}
              <option value={s}>{s}</option>
            {/each}
          </select>
        </label>
        <div class="flex flex-1 flex-col gap-1">
          <span class="text-xs text-gray-400">Search</span>
          <SearchField bind:value={hunterSearch} placeholder="Filter by name or skill…" />
        </div>
      </div>
      <div class="mt-3 flex flex-wrap gap-2">
        <FilterChip active={hunterLevel == null} onclick={() => (hunterLevel = null)}>
          All ranks
        </FilterChip>
        {#each [1, 2, 3, 4, 5] as lv}
          <FilterChip active={hunterLevel === lv} onclick={() => (hunterLevel = lv)}>
            {ROMAN[lv]}
          </FilterChip>
        {/each}
      </div>
    </Card>

    {#if hunterLoading}
      <div class="space-y-2">
        {#each Array(6) as _}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else if hunterError}
      <EmptyState title="Couldn't load charms" hint={hunterError} />
    {:else if hunterFamilies.length === 0}
      <EmptyState title="No charms found" hint="Try clearing the filters." />
    {:else}
      <p class="mb-2 text-xs text-[var(--theme-text-muted)]">
        {hunterFiltered.length} charms in {hunterFamilies.length} families
      </p>
      <div class="space-y-3">
        {#each hunterFamilies as fam}
          {@const famOpen = !collapsed.has(`mhw:${fam.stem}`)}
          <Card class="p-4">
            <button
              type="button"
              onclick={() => toggleFam(`mhw:${fam.stem}`)}
              aria-expanded={famOpen}
              aria-label="{famOpen ? 'Collapse' : 'Expand'} {fam.stem}"
              class="w-full text-left focus-visible:outline-none focus-visible:ring-2 rounded-lg"
            >
              <span class="flex items-center gap-2">
                <ItemIcon
                  iconUrl={fam.chain[0]?.icon_url}
                  iconName={fam.chain[0]?.skill1_name}
                  iconColor={fam.chain[0]?.icon_color}
                  size={28}
                  alt=""
                />
                <span class="text-sm font-semibold text-gray-100">{fam.stem}</span>
                <span class="text-[11px] font-normal text-gray-400">
                  · {fam.chain.length} rank{fam.chain.length === 1 ? '' : 's'}
                </span>
                <ChevronDown
                  class="ml-auto h-4 w-4 shrink-0 text-gray-400 transition-transform motion-safe:transition-transform motion-reduce:transition-none {famOpen
                    ? 'rotate-180'
                    : ''}"
                  aria-hidden="true"
                />
              </span>
            </button>
            {#if famOpen}
              <div class="space-y-2 mt-2">
                {#each fam.chain as c}
                  <button
                    type="button"
                    onclick={() => openCharm(c.id)}
                    aria-label="Open {c.name}"
                    class="w-full text-left rounded-lg border border-gray-800 p-3 min-h-[44px] focus-visible:outline-none focus-visible:ring-2 hover:border-[var(--theme-border-strong)] transition-colors motion-safe:transition-colors motion-reduce:transition-none"
                  >
                    <span class="flex flex-wrap items-center gap-2">
                      <ItemIcon
                        iconUrl={c.icon_url}
                        iconName={c.skill1_name}
                        iconColor={c.icon_color}
                        size={28}
                        alt=""
                      />
                      <span class="text-sm font-medium text-gray-100">{c.name}</span>
                      {#if c.charm_level > 0}
                        <Badge>{ROMAN[c.charm_level]}</Badge>
                      {/if}
                      <Badge>Rarity {c.rarity}</Badge>
                      <span class="ml-auto flex flex-wrap gap-2">
                        {#if c.skill1_name}
                          <span class="text-xs text-gray-200">
                            {c.skill1_name}
                            <span class="font-semibold text-emerald-400">+{c.skill1_level}</span>
                          </span>
                        {/if}
                        {#if c.skill2_name}
                          <span class="text-xs text-gray-200">
                            {c.skill2_name}
                            <span class="font-semibold text-emerald-400">+{c.skill2_level}</span>
                          </span>
                        {/if}
                      </span>
                    </span>
                  </button>
                {/each}
              </div>
            {/if}
          </Card>
        {/each}
      </div>
    {/if}
  {:else if isMhwilds}
    <Card class="mb-4 p-4">
      <div class="flex flex-wrap items-end gap-3">
        <label class="flex min-w-52 flex-1 flex-col gap-1 text-xs text-gray-400">
          Skill
          <select
            class="rounded-md border border-gray-700 bg-gray-900 px-2 py-2 text-sm text-gray-100"
            value={wildsSkill}
            onchange={(e) => {
              wildsSkill = (e.target as HTMLSelectElement).value
            }}
          >
            <option value="">All skills</option>
            {#each wildsSkills as s}
              <option value={s}>{s}</option>
            {/each}
          </select>
        </label>
        <div class="flex flex-1 flex-col gap-1">
          <span class="text-xs text-gray-400">Search</span>
          <SearchField bind:value={wildsSearch} placeholder="Filter by skill…" />
        </div>
      </div>
    </Card>

    {#if wildsLoading}
      <div class="space-y-2">
        {#each Array(6) as _}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else if wildsError}
      <EmptyState title="Couldn't load charms" hint={wildsError} />
    {:else if wildsFamilies.length === 0}
      <EmptyState title="No charms found" hint="Try clearing the filters." />
    {:else}
      <p class="mb-2 text-xs text-[var(--theme-text-muted)]">
        {wildsFamilies.length} families
      </p>
      <div class="space-y-3">
        {#each wildsFamilies as fam}
          {@const famOpen = !collapsed.has(`wilds:${fam.stem}`)}
          <Card class="p-4">
            <button
              type="button"
              onclick={() => toggleFam(`wilds:${fam.stem}`)}
              aria-expanded={famOpen}
              aria-label="{famOpen ? 'Collapse' : 'Expand'} {fam.stem}"
              class="w-full text-left focus-visible:outline-none focus-visible:ring-2 rounded-lg"
            >
              <span class="flex items-center gap-2">
                <ItemIcon
                  iconUrl={fam.url}
                  iconName={fam.stem}
                  iconColor={fam.color}
                  size={28}
                  alt=""
                />
                <span class="text-sm font-semibold text-gray-100">{fam.stem}</span>
                <span class="text-[11px] font-normal text-gray-400"> · max +{fam.points}</span>
                <ChevronDown
                  class="ml-auto h-4 w-4 shrink-0 text-gray-400 transition-transform motion-safe:transition-transform motion-reduce:transition-none {famOpen
                    ? 'rotate-180'
                    : ''}"
                  aria-hidden="true"
                />
              </span>
            </button>
            {#if famOpen}
              <div class="space-y-2 mt-2">
                {#each fam.chain as c}
                  {@const rowColor = skillCharmColor(c.skills[0]?.skill_name)}
                  <button
                    type="button"
                    onclick={() => openCharm(c.id)}
                    aria-label="Open {fam.stem} talisman"
                    class="w-full text-left rounded-lg border border-gray-800 p-3 min-h-[44px] focus-visible:outline-none focus-visible:ring-2 hover:border-[var(--theme-border-strong)] transition-colors motion-safe:transition-colors motion-reduce:transition-none"
                  >
                    <span class="flex flex-wrap items-center gap-2">
                      <ItemIcon
                        iconUrl={charmIconUrl(rowColor)}
                        iconName={c.skills[0]?.skill_name}
                        iconColor={rowColor}
                        size={28}
                        alt=""
                      />
                      <Badge>{c.charm_type}</Badge>
                      <span class="ml-auto flex flex-wrap gap-2">
                        {#each c.skills as s}
                          <span class="text-xs text-gray-200">
                            {s.skill_name}
                            <span class="font-semibold text-emerald-400">+{s.points}</span>
                          </span>
                        {/each}
                      </span>
                    </span>
                  </button>
                {/each}
              </div>
            {/if}
          </Card>
        {/each}
      </div>
    {/if}
  {:else}
    <Card class="mb-4 p-4">
      <div class="flex flex-wrap items-end gap-3">
        <label class="flex min-w-52 flex-1 flex-col gap-1 text-xs text-gray-400">
          Skill
          <select
            class="rounded-md border border-gray-700 bg-gray-900 px-2 py-2 text-sm text-gray-100"
            value={skillId ?? ''}
            onchange={(e) => {
              const v = (e.target as HTMLSelectElement).value
              skillId = v === '' ? null : Number(v)
            }}
          >
            <option value="">Select a skill…</option>
            {#each skills as s}
              <option value={s.id}>{s.name}</option>
            {/each}
          </select>
        </label>
        <label class="flex flex-col gap-1 text-xs text-gray-400">
          Min points
          <select
            class="rounded-md border border-gray-700 bg-gray-900 px-2 py-2 text-sm text-gray-100"
            value={minPoints}
            onchange={(e) => {
              minPoints = Number((e.target as HTMLSelectElement).value)
            }}
          >
            {#each [5, 8, 10, 13, 15] as p}
              <option value={p}>+{p}</option>
            {/each}
          </select>
        </label>
        <div class="flex flex-1 flex-col gap-1">
          <span class="text-xs text-gray-400">Filter results</span>
          <SearchField bind:value={searchTerm} placeholder="Filter by skill…" />
        </div>
      </div>
      {#if types.length > 2}
        <div class="mt-3 flex flex-wrap gap-2">
          {#each types as t}
            <FilterChip active={typeFilter === t} onclick={() => (typeFilter = t)}>{t}</FilterChip>
          {/each}
        </div>
      {/if}
    </Card>

    {#if skillId == null}
      <EmptyState
        title="Pick a skill"
        hint="Choose a skill above to list excavated charms granting it."
      />
    {:else if loading}
      <div class="space-y-2">
        {#each Array(6) as _}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else if error}
      <EmptyState title="Couldn't load charms" hint={error} />
    {:else if filtered.length === 0}
      <EmptyState title="No charms found" hint="Try lowering min points." />
    {:else}
      <p class="mb-2 text-xs text-[var(--theme-text-muted)]">{filtered.length} charms</p>
      <div class="space-y-2">
        {#each filtered as c}
          {@const charmColor = skillCharmColor(c.skills[0]?.skill_name)}
          <Card class="p-3">
            <button
              type="button"
              onclick={() => openCharm(c.id)}
              aria-label="Open {c.skills.map((s) => s.skill_name).join(', ') || c.charm_type} charm"
              class="w-full text-left rounded-lg min-h-[44px] focus-visible:outline-none focus-visible:ring-2"
            >
              <div class="flex flex-wrap items-center gap-2">
                <ItemIcon
                  iconUrl={charmIconUrl(charmColor)}
                  iconName={c.skills[0]?.skill_name}
                  iconColor={charmColor}
                  size={28}
                  alt=""
                />
                <Badge>{c.charm_type}</Badge>
                {#if c.charm_table != null}
                  <span class="text-xs text-gray-400">table {c.charm_table}</span>
                {/if}
                <span class="text-xs text-gray-400">{c.slots} slot{c.slots === 1 ? '' : 's'}</span>
                <span class="ml-auto flex flex-wrap gap-2">
                  {#each c.skills as s}
                    <span class="text-xs text-gray-200">
                      {s.skill_name}
                      <span class="font-semibold text-emerald-400">+{s.points}</span>
                    </span>
                  {/each}
                </span>
              </div>
            </button>
          </Card>
        {/each}
      </div>
    {/if}
  {/if}
</div>
