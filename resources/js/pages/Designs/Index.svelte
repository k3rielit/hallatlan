<script lang="ts">
    import { Link, router, useForm } from '@inertiajs/svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { DesignOption } from '../../types';

    let { designs }: { designs: DesignOption[] } = $props();

    const form = useForm({ name: '', based_on: null as number | null });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/designs');
    }

    function destroy(design: DesignOption) {
        if (confirm(`Biztosan törlöd ezt a dizájnt: ${design.name}? A feltöltött képei is elvesznek.`)) {
            router.delete(`/designs/${design.id}`);
        }
    }
</script>

<AppLayout title="Dizájnok">
    <form class="flex max-w-2xl flex-col gap-3 rounded border border-stone-200 bg-white p-4" onsubmit={submit}>
        <h2 class="font-semibold">Új dizájn</h2>
        <label class="flex flex-col gap-1">
            <span>Név</span>
            <input class="field" autocomplete="off" bind:value={form.name} />
            {#if form.errors.name}<span class="error">{form.errors.name}</span>{/if}
        </label>
        <label class="flex flex-col gap-1">
            <span>Kiindulás</span>
            <select class="field" bind:value={form.based_on}>
                <option value={null}>Üres, fehér kártya</option>
                {#each designs as design (design.id)}
                    <option value={design.id}>Másolat erről: {design.name}</option>
                {/each}
            </select>
        </label>
        <button class="button self-start" disabled={form.processing}>Létrehozás</button>
    </form>

    <ul class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
        {#each designs as design (design.id)}
            <li class="flex flex-wrap items-center gap-4 px-4 py-3">
                {#each ['front', 'back'] as side (side)}
                    <img
                        class="w-36 border border-stone-200"
                        src={`/designs/${design.id}/preview/${side}`}
                        alt={side === 'front' ? 'Előlap' : 'Hátlap'}
                    />
                {/each}
                <span class="grow font-semibold">{design.name}</span>
                <div class="flex gap-4 text-sm">
                    <Link class="link" href={`/designs/${design.id}/edit`}>Szerkesztés</Link>
                    {#if designs.length > 1}
                        <button class="link" type="button" onclick={() => destroy(design)}>Törlés</button>
                    {/if}
                </div>
            </li>
        {/each}
    </ul>
</AppLayout>
