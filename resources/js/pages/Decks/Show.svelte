<script lang="ts">
    import { Link, router, useForm } from '@inertiajs/svelte';
    import AnswerReveal from '../../components/AnswerReveal.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { statusLabels, type Card, type Deck } from '../../types';

    let { deck, cards }: { deck: Deck; cards: Card[] } = $props();

    // The form starts from the props once and is not reset by later changes.
    // svelte-ignore state_referenced_locally
    const form = useForm({ name: deck.name, description: deck.description ?? '' });

    let isMoving = $state(false);
    let rejected = $derived(cards.filter((card) => card.status === 'rejected').length);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.put(`/decks/${deck.id}`, { preserveScroll: true });
    }

    function move(from: number, to: number) {
        const ids = cards.map((card) => card.public_id);
        const [moved] = ids.splice(from, 1);
        ids.splice(to, 0, moved);

        router.put(
            `/decks/${deck.id}/cards`,
            { card_ids: ids },
            {
                preserveScroll: true,
                onStart: () => (isMoving = true),
                onFinish: () => (isMoving = false),
            },
        );
    }

    function destroy() {
        if (confirm(`Biztosan törlöd ezt a paklit: ${deck.name}? A kártyák megmaradnak.`)) {
            router.delete(`/decks/${deck.id}`);
        }
    }
</script>

<AppLayout title={deck.name}>
    <details class="max-w-2xl rounded border border-stone-200 bg-white">
        <summary class="cursor-pointer px-4 py-3 font-semibold">Név, leírás, törlés</summary>
        <form class="flex flex-col gap-3 border-t border-stone-200 p-4" onsubmit={submit}>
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
            <div class="flex items-center gap-4">
                <button class="button" disabled={form.processing}>Mentés</button>
                <button class="link" type="button" onclick={destroy}>Pakli törlése</button>
            </div>
        </form>
    </details>

    {#if deck.description}<p class="text-stone-700">{deck.description}</p>{/if}

    {#if cards.length === 0}
        <p class="text-stone-700">
            Ez a pakli még üres. A <Link class="link" href="/cards">Kártyák</Link> oldalon jelöld ki a kártyákat, és tedd őket
            ebbe a pakliba.
        </p>
    {:else}
        <Link class="button self-start" href={`/prints/create?deck=${deck.id}`}>Pakli nyomtatása</Link>
        <p class="text-sm text-stone-600">
            {cards.length} kártya. Nyomtatáskor ez a sorrend számít.
            {#if rejected > 0}Az elvetett kártyák ({rejected}) kimaradnak a nyomtatásból.{/if}
        </p>
        <ol class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
            {#each cards as card, position (card.public_id)}
                <li class="flex gap-3 px-4 py-3">
                    <span class="w-8 shrink-0 text-sm text-stone-500">{position + 1}.</span>
                    <div class="flex grow flex-col gap-1">
                        <p class="whitespace-pre-line">{card.question}</p>
                        <p class="text-sm font-semibold text-stone-600">{statusLabels[card.status]}</p>
                        <AnswerReveal cardId={card.public_id} />
                    </div>
                    <div class="flex items-start gap-3 text-sm">
                        <button
                            class="link disabled:opacity-40"
                            type="button"
                            disabled={position === 0 || isMoving}
                            onclick={() => move(position, position - 1)}>Feljebb</button
                        >
                        <button
                            class="link disabled:opacity-40"
                            type="button"
                            disabled={position === cards.length - 1 || isMoving}
                            onclick={() => move(position, position + 1)}>Lejjebb</button
                        >
                        <button
                            class="link"
                            type="button"
                            onclick={() =>
                                router.delete(`/decks/${deck.id}/cards/${card.public_id}`, { preserveScroll: true })}
                            >Kivétel</button
                        >
                    </div>
                </li>
            {/each}
        </ol>
    {/if}
</AppLayout>
