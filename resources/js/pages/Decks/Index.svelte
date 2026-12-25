<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { Deck } from '../../types';

    let { decks }: { decks: (Deck & { cards: number })[] } = $props();

    const form = useForm({ name: '', description: '' });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/decks');
    }
</script>

<AppLayout title="Paklik">
    <form class="flex max-w-2xl flex-col gap-3 rounded border border-stone-200 bg-white p-4" onsubmit={submit}>
        <h2 class="font-semibold">Új pakli</h2>
        <label class="flex flex-col gap-1">
            <span>Név</span>
            <input class="field" autocomplete="off" bind:value={form.name} />
            {#if form.errors.name}<span class="error">{form.errors.name}</span>{/if}
        </label>
        <label class="flex flex-col gap-1">
            <span>Leírás (nem kötelező)</span>
            <input class="field" autocomplete="off" bind:value={form.description} />
            {#if form.errors.description}<span class="error">{form.errors.description}</span>{/if}
        </label>
        <button class="button self-start" disabled={form.processing}>Létrehozás</button>
    </form>

    {#if decks.length === 0}
        <p class="text-stone-700">Még nincs pakli. Egy pakliba összegyűjtheted azokat a kártyákat, amelyekkel játszanál.</p>
    {:else}
        <ul class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
            {#each decks as deck (deck.id)}
                <li class="flex items-start justify-between gap-4 px-4 py-3">
                    <div class="flex flex-col gap-1">
                        <Link class="link self-start" href={`/decks/${deck.id}`}>{deck.name}</Link>
                        {#if deck.description}<p class="text-sm text-stone-600">{deck.description}</p>{/if}
                    </div>
                    <span class="shrink-0 text-sm text-stone-600">{deck.cards} kártya</span>
                </li>
            {/each}
        </ul>
    {/if}
</AppLayout>
