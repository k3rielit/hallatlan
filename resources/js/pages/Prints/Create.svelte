<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';
    import CardFormatForm from '../../components/CardFormatForm.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { statusLabels, type CardFormat, type CardStatus, type Deck, type DesignOption, type Printer, type Tag } from '../../types';

    interface Props {
        printers: Printer[];
        statuses: { status: CardStatus; count: number }[];
        tags: Tag[];
        decks: Deck[];
        designs: DesignOption[];
        design_id: number;
        chosen_deck: number | null;
        format: CardFormat;
    }

    let { printers, statuses, tags, decks, designs, design_id, chosen_deck, format }: Props = $props();

    let unsavedFormat = $state(false);

    // The form starts from the props once and is not reset by later changes.
    // svelte-ignore state_referenced_locally
    const form = useForm({
        printer_id: printers[0]?.id ?? 0,
        statuses: ['verified'] as CardStatus[],
        tag: null as number | null,
        deck: chosen_deck,
        design_id,
        only_new: false,
        guides: 'marks',
        answer: 'book',
        gutter: '0',
        cards: '',
    });

    const countOf = (status: CardStatus) => statuses.find((other) => other.status === status)?.count ?? 0;
    let cardCount = $derived(statuses.reduce((sum, { count }) => sum + count, 0));

    let printer = $derived(printers.find((printer) => printer.id === form.printer_id));

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/prints');
    }
</script>

<AppLayout title="Nyomtatás">
    {#if printers.length === 0}
        <p class="text-stone-700">Nyomtatás előtt vegyél fel egy nyomtatót.</p>
        <Link class="button self-start" href="/printers/create">Új nyomtató</Link>
    {:else if cardCount === 0}
        <p class="text-stone-700">Még nincs nyomtatható kártya. Hozz létre egyet, vagy importálj egy CSV-t.</p>
        <div class="flex flex-wrap gap-3">
            <Link class="button" href="/cards/create">Új kártya</Link>
            <Link class="button-secondary" href="/imports/create">Importálás</Link>
        </div>
    {:else}
        <CardFormatForm {format} bind:unsaved={unsavedFormat} />
        <form class="flex max-w-2xl flex-col gap-4" onsubmit={submit}>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Nyomtató</span>
                <select class="field" bind:value={form.printer_id}>
                    {#each printers as printer (printer.id)}
                        <option value={printer.id}>{printer.name} ({printer.paper})</option>
                    {/each}
                </select>
                {#if form.errors.printer_id}<span class="error">{form.errors.printer_id}</span>{/if}
            </label>
            {#if printer && !printer.calibrated_at}
                <p class="rounded border border-amber-300 bg-amber-50 px-4 py-2">
                    Ez a nyomtató még nincs kalibrálva, a két oldal elcsúszhat egymáshoz képest.
                    <Link class="link" href={`/printers/${printer.id}/calibration`}>Kalibrálás</Link>
                </p>
            {/if}
            <fieldset class="flex flex-col gap-1">
                <legend class="font-semibold">Kártyák állapota</legend>
                {#each statuses as { status, count } (status)}
                    <label class="flex items-center gap-2">
                        <input type="checkbox" value={status} bind:group={form.statuses} />
                        {statusLabels[status]} ({count})
                    </label>
                {/each}
                {#if countOf('verified') === 0}
                    <p class="text-sm text-stone-600">
                        Még nincs ellenőrzött kártyád. Az <Link class="link" href="/prompts/fact-check">AI-prompt</Link> oldalon
                        ellenőriztetheted őket, vagy jelölj be más állapotot is.
                    </p>
                {/if}
            </fieldset>
            <label class="flex items-center gap-2">
                <input type="checkbox" bind:checked={form.only_new} />
                Csak a még ki nem nyomtatott kártyák
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Pakli</span>
                <select class="field" bind:value={form.deck}>
                    <option value={null}>Minden kártya</option>
                    {#each decks as deck (deck.id)}
                        <option value={deck.id}>{deck.name}</option>
                    {/each}
                </select>
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Címke</span>
                <select class="field" bind:value={form.tag}>
                    <option value={null}>Mind</option>
                    {#each tags as tag (tag.id)}
                        <option value={tag.id}>{tag.name}</option>
                    {/each}
                </select>
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Dizájn</span>
                <select class="field" bind:value={form.design_id}>
                    {#each designs as design (design.id)}
                        <option value={design.id}>{design.name}</option>
                    {/each}
                </select>
                {#if form.errors.design_id}<span class="error">{form.errors.design_id}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Vágási segédlet</span>
                <select class="field" bind:value={form.guides}>
                    <option value="marks">Jelek a margón</option>
                    <option value="lines">Vonalak a kártyák körül</option>
                    <option value="none">Nincs</option>
                </select>
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">A válasz akkor áll jól, ha a kártyát</span>
                <select class="field" bind:value={form.answer}>
                    <option value="book">oldalra fordítod, mint egy könyv lapját</option>
                    <option value="tumble">felülről lefelé fordítod át</option>
                </select>
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">Hézag a kártyák között (mm)</span>
                <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.gutter} />
                {#if form.errors.gutter}<span class="error">{form.errors.gutter}</span>{/if}
            </label>
            {#if form.errors.cards}
                <p class="error whitespace-pre-line" role="alert">{form.errors.cards}</p>
            {/if}
            <button class="button self-start" disabled={form.processing || unsavedFormat || form.statuses.length === 0}>
                {form.processing ? 'Készül…' : 'PDF készítése'}
            </button>
        </form>
    {/if}
</AppLayout>
