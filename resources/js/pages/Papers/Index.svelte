<script lang="ts">
    import { Link, router, useForm } from '@inertiajs/svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { Paper } from '../../types';

    interface Props {
        papers: (Paper & { width: string; height: string; printers: string[] })[];
    }

    let { papers }: Props = $props();

    const form = useForm({ name: '', width: '', height: '' });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/papers', { onSuccess: () => form.reset() });
    }

    function destroy(paper: Paper) {
        if (confirm(`Biztosan törlöd ezt a papírméretet: ${paper.name}?`)) {
            router.delete(`/papers/${paper.id}`);
        }
    }
</script>

<AppLayout title="Papírméretek">
    <Link class="link self-start" href="/printers">Vissza a nyomtatókhoz</Link>

    <form class="flex max-w-2xl flex-col gap-3 rounded border border-stone-200 bg-white p-4" onsubmit={submit}>
        <h2 class="font-semibold">Új papírméret</h2>
        <label class="flex flex-col gap-1">
            <span>Név</span>
            <input class="field" autocomplete="off" bind:value={form.name} />
            {#if form.errors.name}<span class="error">{form.errors.name}</span>{/if}
        </label>
        <div class="flex flex-wrap gap-4">
            <label class="flex flex-col gap-1">
                <span>Szélesség (mm)</span>
                <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.width} />
                {#if form.errors.width}<span class="error">{form.errors.width}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span>Magasság (mm)</span>
                <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.height} />
                {#if form.errors.height}<span class="error">{form.errors.height}</span>{/if}
            </label>
        </div>
        <button class="button self-start" disabled={form.processing}>Hozzáadás</button>
    </form>

    <ul class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
        {#each papers as paper (paper.id)}
            <li class="flex items-center justify-between gap-4 px-4 py-3">
                <span><strong>{paper.name}</strong>, {paper.width}×{paper.height} mm</span>
                {#if paper.printers.length}
                    <span class="text-sm text-stone-600">Használja: {paper.printers.join(', ')}</span>
                {:else}
                    <button class="link text-sm" type="button" onclick={() => destroy(paper)}>Törlés</button>
                {/if}
            </li>
        {/each}
    </ul>
</AppLayout>
