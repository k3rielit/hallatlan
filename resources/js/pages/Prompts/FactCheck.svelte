<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import CopyPrompt from '../../components/CopyPrompt.svelte';
    import PromptTabs from '../../components/PromptTabs.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { statuses, statusLabels, type CardStatus, type Deck, type Tag } from '../../types';

    interface Props {
        prompt: string;
        matching: number;
        filters: { status: CardStatus; tag: number | null; deck: number | null };
        tags: Tag[];
        decks: Deck[];
    }

    let { prompt, matching, filters, tags, decks }: Props = $props();

    let status = $state(untrack(() => filters.status));
    let tag = $state(untrack(() => filters.tag?.toString() ?? ''));
    let deck = $state(untrack(() => filters.deck?.toString() ?? ''));
    let limit = $state<number | null>(30);

    let isValidLimit = $derived(limit !== null && Number.isInteger(limit) && limit >= 1);
    let query = $derived(Object.fromEntries(Object.entries({ status, tag, deck }).filter(([, value]) => value)));
    let exported = $derived(isValidLimit ? Math.min(limit!, matching) : 0);

    function refresh() {
        router.get('/prompts/fact-check', query, { preserveState: true, preserveScroll: true, replace: true });
    }
</script>

<AppLayout title="AI-prompt">
    <PromptTabs />
    <div class="flex max-w-2xl flex-col gap-6">
        <section class="flex flex-col gap-3">
            <h2 class="text-lg font-semibold">1. Töltsd le az ellenőrizendő kártyákat</h2>
            <div class="flex flex-wrap gap-3">
                <label class="flex flex-col gap-1">
                    <span class="text-sm">Állapot</span>
                    <select class="field" bind:value={status} onchange={refresh}>
                        {#each statuses as option (option)}
                            <option value={option}>{statusLabels[option]}</option>
                        {/each}
                    </select>
                </label>
                <label class="flex flex-col gap-1">
                    <span class="text-sm">Címke</span>
                    <select class="field" bind:value={tag} onchange={refresh}>
                        <option value="">Mind</option>
                        {#each tags as option (option.id)}
                            <option value={option.id.toString()}>{option.name}</option>
                        {/each}
                    </select>
                </label>
                <label class="flex flex-col gap-1">
                    <span class="text-sm">Pakli</span>
                    <select class="field" bind:value={deck} onchange={refresh}>
                        <option value="">Mind</option>
                        {#each decks as option (option.id)}
                            <option value={option.id.toString()}>{option.name}</option>
                        {/each}
                    </select>
                </label>
                <label class="flex w-40 flex-col gap-1">
                    <span class="text-sm">Legfeljebb ennyi</span>
                    <input class="field" type="number" min="1" bind:value={limit} />
                </label>
            </div>
            <p class="text-sm text-stone-600">
                {matching} kártya felel meg, ebből {exported} kerül a fájlba. Kisebb adagokkal az AI alaposabban dolgozik.
                Az importált kártyák állapota megváltozik, így legközelebb a következő adagot kapod.
            </p>
            {#if exported > 0}
                <a
                    class="button self-start"
                    href={`/card-export?${new URLSearchParams({ ...query, limit: String(limit) })}`}
                    download
                >
                    CSV letöltése ({exported} kártya)
                </a>
            {/if}
        </section>

        <section class="flex flex-col gap-3">
            <h2 class="text-lg font-semibold">2. Másold ki a promptot</h2>
            <CopyPrompt {prompt} />
        </section>

        <section class="flex flex-col gap-3">
            <h2 class="text-lg font-semibold">3. Ellenőriztesd</h2>
            <p class="text-stone-700">
                Nyiss új beszélgetést, kapcsold be a webes keresést, csatold a CSV-t, és illeszd be a promptot. Ne abban
                a beszélgetésben ellenőriztesd a kérdéseket, amelyikben készültek. Ha te is játszani fogsz, kérd az
                eredményt letölthető fájlként, és ne nézz bele.
            </p>
        </section>

        <section class="flex flex-col gap-3">
            <h2 class="text-lg font-semibold">4. Importáld az eredményt</h2>
            <p class="text-stone-700">
                Az <Link class="link" href="/imports/create">Importálás</Link> oldalon előbb látod, mi változna. Az ellenőrzés
                csak az állapotot, a forrást és a megjegyzést írja át. Ha az előnézet szerint egy kérdés vagy válasz is változik,
                az AI eltért a kéréstől.
            </p>
        </section>
    </div>
</AppLayout>
