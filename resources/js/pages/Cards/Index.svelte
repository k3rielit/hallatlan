<script lang="ts">
    import { Link, router, useForm } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import AnswerReveal from '../../components/AnswerReveal.svelte';
    import Pagination from '../../components/Pagination.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { statuses, statusLabels, type Card, type CardStatus, type Deck, type Paginator, type Tag } from '../../types';

    interface Props {
        cards: Paginator<Card>;
        tags: Tag[];
        decks: Deck[];
        filters: { search: string | null; tag: number | null; deck: number | null; status: CardStatus | null; printed: boolean | null };
    }

    let { cards, tags, decks, filters }: Props = $props();

    let search = $state(untrack(() => filters.search ?? ''));
    let tag = $state(untrack(() => filters.tag?.toString() ?? ''));
    let deck = $state(untrack(() => filters.deck?.toString() ?? ''));
    let targetDeck = $state(untrack(() => decks[0]?.id.toString() ?? ''));
    let status = $state<string>(untrack(() => filters.status ?? ''));
    let printed = $state(untrack(() => filters.printed?.toString() ?? ''));

    const tagging = useForm({ card_ids: [] as string[], tag: '' });

    let isFiltered = $derived(Boolean(filters.search || filters.tag || filters.deck || filters.status || filters.printed !== null));
    let activeQuery = $derived(
        new URLSearchParams(
            Object.entries(filters).flatMap(([name, value]) => (value === null ? [] : [[name, String(value)]])),
        ).toString(),
    );
    let allSelected = $derived(cards.data.length > 0 && tagging.card_ids.length === cards.data.length);

    function applyFilters(event?: SubmitEvent) {
        event?.preventDefault();
        tagging.card_ids = [];

        const query = Object.fromEntries(Object.entries({ search, tag, deck, status, printed }).filter(([, value]) => value));
        router.get('/cards', query, { preserveState: true });
    }

    function toggleAll() {
        tagging.card_ids = allSelected ? [] : cards.data.map((card) => card.public_id);
    }

    function addTag(event: SubmitEvent) {
        event.preventDefault();
        tagging.post('/card-tags', { preserveScroll: true, onSuccess: () => tagging.reset() });
    }

    let selectionQuery = $derived(new URLSearchParams(tagging.card_ids.map((id) => ['cards[]', id])).toString());

    function addToDeck(event: SubmitEvent) {
        event.preventDefault();
        router.post(
            `/decks/${targetDeck}/cards`,
            { card_ids: $state.snapshot(tagging.card_ids) },
            { preserveScroll: true, onSuccess: () => (tagging.card_ids = []) },
        );
    }
</script>

<AppLayout title="Kártyák">
    <div class="flex flex-wrap gap-3">
        <Link class="button" href="/cards/create">Új kártya</Link>
        <Link class="button-secondary" href="/imports/create">Importálás</Link>
        <a class="button-secondary" href={`/card-export?${activeQuery}`} download>
            {isFiltered ? 'Szűrt kártyák exportálása' : 'Exportálás'}
        </a>
    </div>

    <form class="flex flex-wrap items-end gap-3" onsubmit={applyFilters}>
        <label class="flex grow flex-col gap-1">
            <span class="text-sm">Keresés a kérdésekben</span>
            <input class="field" type="search" bind:value={search} />
        </label>
        <label class="flex flex-col gap-1">
            <span class="text-sm">Címke</span>
            <select class="field" bind:value={tag} onchange={() => applyFilters()}>
                <option value="">Mind</option>
                {#each tags as option (option.id)}
                    <option value={option.id.toString()}>{option.name}</option>
                {/each}
            </select>
        </label>
        {#if decks.length}
            <label class="flex flex-col gap-1">
                <span class="text-sm">Pakli</span>
                <select class="field" bind:value={deck} onchange={() => applyFilters()}>
                    <option value="">Mind</option>
                    {#each decks as option (option.id)}
                        <option value={option.id.toString()}>{option.name}</option>
                    {/each}
                </select>
            </label>
        {/if}
        <label class="flex flex-col gap-1">
            <span class="text-sm">Állapot</span>
            <select class="field" bind:value={status} onchange={() => applyFilters()}>
                <option value="">Mind</option>
                {#each statuses as option (option)}
                    <option value={option}>{statusLabels[option]}</option>
                {/each}
            </select>
        </label>
        <label class="flex flex-col gap-1">
            <span class="text-sm">Nyomtatás</span>
            <select class="field" bind:value={printed} onchange={() => applyFilters()}>
                <option value="">Mind</option>
                <option value="false">Még nincs kinyomtatva</option>
                <option value="true">Kinyomtatva</option>
            </select>
        </label>
        <button class="button-secondary">Keresés</button>
    </form>

    {#if cards.data.length}
        <form class="flex flex-wrap items-center gap-3" onsubmit={addTag}>
            <label class="flex items-center gap-2">
                <input type="checkbox" checked={allSelected} onchange={toggleAll} />
                Az oldal összes kártyája
            </label>
            <input
                class="rounded border border-stone-300 bg-white px-3 py-1"
                aria-label="Új címke a kijelölt kártyákra"
                placeholder="Címke"
                list="bulk-tags"
                bind:value={tagging.tag}
            />
            <datalist id="bulk-tags">
                {#each tags as option (option.id)}<option value={option.name}></option>{/each}
            </datalist>
            <button class="button-secondary py-1" disabled={!tagging.card_ids.length || tagging.processing}>
                Címkézés ({tagging.card_ids.length})
            </button>
            {#if tagging.errors.tag}<span class="error">{tagging.errors.tag}</span>{/if}
        </form>

        {#if tagging.card_ids.length}
            <div class="flex flex-wrap items-center gap-3">
                {#if decks.length}
                    <form class="flex items-center gap-3" onsubmit={addToDeck}>
                        <select
                            class="rounded border border-stone-300 bg-white px-3 py-1"
                            aria-label="Pakli a kijelölt kártyáknak"
                            bind:value={targetDeck}
                        >
                            {#each decks as option (option.id)}
                                <option value={option.id.toString()}>{option.name}</option>
                            {/each}
                        </select>
                        <button class="button-secondary py-1">Pakliba ({tagging.card_ids.length})</button>
                    </form>
                {:else}
                    <Link class="link" href="/decks">Pakli létrehozása</Link>
                {/if}
                <a class="button-secondary py-1" href={`/card-export?${selectionQuery}`} download>
                    Kijelöltek exportálása ({tagging.card_ids.length})
                </a>
            </div>
        {/if}

        <p class="text-sm text-stone-600">{cards.total} kártya</p>
        <ul class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
            {#each cards.data as card (card.public_id)}
                <li class="flex gap-3 px-4 py-3">
                    <input
                        class="mt-1 self-start"
                        type="checkbox"
                        aria-label={`Kijelölés: ${card.question}`}
                        value={card.public_id}
                        bind:group={tagging.card_ids}
                    />
                    <div class="flex grow flex-col gap-1">
                        <p class="whitespace-pre-line">{card.question}</p>
                        <p class="flex flex-wrap gap-2 text-sm text-stone-600">
                            <span class="font-semibold">{statusLabels[card.status]}</span>
                            {#each card.tags as cardTag (cardTag.id)}
                                <span class="rounded bg-stone-100 px-2">{cardTag.name}</span>
                            {/each}
                        </p>
                        <AnswerReveal cardId={card.public_id} />
                    </div>
                    <Link class="link self-start text-sm" href={`/cards/${card.public_id}/edit`}>Szerkesztés</Link>
                </li>
            {/each}
        </ul>

        <Pagination links={cards.links} />
    {:else if isFiltered}
        <p>Nincs a szűrésnek megfelelő kártya. <Link class="link" href="/cards">Szűrők törlése</Link></p>
    {:else}
        <p>Még nincs egyetlen kártya sem. Hozz létre egyet, vagy importálj egy CSV-t.</p>
    {/if}
</AppLayout>
