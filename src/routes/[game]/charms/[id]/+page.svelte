<script lang="ts">
  import { page } from '$app/state'
  import { goto } from '$app/navigation'
  import ErrorState from '#lib/components/ui/error-state.svelte'
  import { api, type HunterCharmView, type CharmView } from '#lib/api'
  import DetailHeader from '#lib/components/detail-header.svelte'
  import Card from '#lib/components/ui/card.svelte'
  import Skeleton from '#lib/components/ui/skeleton.svelte'
  import EmptyState from '#lib/components/ui/empty-state.svelte'
  import MaterialList from '#lib/components/material-list.svelte'
  import { selectedGame } from '#lib/stores/game'
  import { skillCharmColor, charmIconUrl } from '#lib/utils/mh'

  const game = $derived($selectedGame)
  const dbId = $derived(game?.dbId)
  const id = $derived(Number(page.params.id))
  const isMhw = $derived(game?.id === 'mhw')

  const ROMAN = ['', 'I', 'II', 'III', 'IV', 'V']

  let hunter = $state<HunterCharmView | null>(null)
  let charm = $state<CharmView | null>(null)
  let loading = $state(true)
  let error = $state<string | null>(null)

  $effect(() => {
    if (dbId == null || !id || Number.isNaN(id)) return
    loading = true
    error = null
    const req = isMhw
      ? api.getHunterCharmDetail(dbId, id).then((d) => {
          hunter = d
          charm = null
        })
      : api.getCharmDetail(dbId, id).then((d) => {
          charm = d
          hunter = null
        })
    req.catch((e) => (error = String(e))).finally(() => (loading = false))
  })

  function openCharm(cid: number) {
    if (!game) return
    goto(`/${game.id}/charms/${cid}`)
  }
</script>

<div class="max-w-5xl mx-auto">
  {#if loading}
    <div class="space-y-3" aria-busy="true">
      <Skeleton lines={2} />
      <Skeleton lines={3} />
    </div>
  {:else if error}
    <ErrorState title="Something went wrong" {error} />
  {:else if isMhw}
    {#if hunter}
      {@const h = hunter}
      <DetailHeader
        title={h.name}
        subtitle={h.charm_level > 0 ? `Hunter Charm ${ROMAN[h.charm_level] ?? ''}` : 'Hunter Charm'}
        iconUrl={h.icon_url}
        tags={[
          {
            label: `Rarity ${h.rarity}`,
            color: 'bg-[var(--theme-bg-elevated)] text-gray-300 border-[var(--theme-border)]',
          },
        ]}
      />
      <section class="mb-6">
        <h2 class="section-title mb-2">Skills</h2>
        <div class="rounded-lg border themed-card p-4 space-y-1.5">
          {#if h.skill1_name}
            <p class="text-sm text-gray-200">
              {h.skill1_name}
              <span class="font-semibold text-emerald-400">+{h.skill1_level}</span>
            </p>
          {/if}
          {#if h.skill2_name}
            <p class="text-sm text-gray-200">
              {h.skill2_name}
              <span class="font-semibold text-emerald-400">+{h.skill2_level}</span>
            </p>
          {/if}
          {#if h.previous_id != null}
            <button
              onclick={() => h.previous_id != null && openCharm(h.previous_id)}
              class="mt-1 text-xs text-[var(--theme-text-accent)] hover:underline min-h-[44px]"
            >
              ← {h.previous_name ?? 'Previous rank'}
            </button>
          {/if}
        </div>
      </section>
      {@const create = h.materials.filter((m) => m.craft_kind === 'Create')}
      {@const upgrade = h.materials.filter((m) => m.craft_kind !== 'Create')}
      {#if create.length > 0 || upgrade.length > 0}
        <section class="mb-6">
          <h2 class="section-title mb-2">Crafting materials</h2>
          <Card class="p-4">
            {#if create.length > 0}
              <p class="mb-1 text-xs text-gray-400">Forge</p>
              <MaterialList materials={create} />
            {/if}
            {#if upgrade.length > 0}
              <p class="mb-1 mt-2 text-xs text-gray-400">Upgrade</p>
              <MaterialList materials={upgrade} />
            {/if}
          </Card>
        </section>
      {/if}
    {:else}
      <EmptyState title="Charm not found" hint="It may belong to another game." />
    {/if}
  {:else if charm}
    {@const color = skillCharmColor(charm.skills[0]?.skill_name)}
    <DetailHeader
      title={charm.skills.map((s) => s.skill_name).join(' / ') || charm.charm_type}
      subtitle={charm.charm_type}
      iconUrl={charmIconUrl(color)}
      tags={[
        {
          label: charm.charm_type,
          color: 'bg-[var(--theme-bg-elevated)] text-gray-300 border-[var(--theme-border)]',
        },
      ]}
    />
    <section class="mb-6">
      <h2 class="section-title mb-2">Skills</h2>
      <div class="rounded-lg border themed-card p-4 space-y-1.5">
        {#each charm.skills as s}
          <p class="text-sm text-gray-200">
            {s.skill_name}
            <span class="font-semibold text-emerald-400">+{s.points}</span>
          </p>
        {/each}
      </div>
    </section>
    <section class="mb-6">
      <h2 class="section-title mb-2">Details</h2>
      <div class="stat-grid gap-2 text-xs">
        <div
          class="rounded border border-[var(--theme-border)] bg-[var(--theme-bg-surface)] p-3 text-center"
        >
          <p class="text-gray-400">Slots</p>
          <p class="font-semibold text-gray-100 tabular-nums">{charm.slots}</p>
        </div>
        {#if charm.charm_table != null}
          <div
            class="rounded border border-[var(--theme-border)] bg-[var(--theme-bg-surface)] p-3 text-center"
          >
            <p class="text-gray-400">Table</p>
            <p class="font-semibold text-gray-100 tabular-nums">{charm.charm_table}</p>
          </div>
        {/if}
      </div>
    </section>
  {/if}
</div>
