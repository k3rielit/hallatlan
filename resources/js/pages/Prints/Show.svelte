<script lang="ts">
    import { Link, router, useForm } from '@inertiajs/svelte';
    import PrintInstructions from '../../components/PrintInstructions.svelte';
    import SheetDownloads from '../../components/SheetDownloads.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { printStateLabels, statusLabels, type CardStatus, type PrintRun, type PrintState } from '../../types';

    interface Props {
        has_files: boolean;
        run: PrintRun;
        cards: { public_id: string; question: string; status: CardStatus; sheet: number }[];
    }

    let { has_files, run, cards }: Props = $props();

    const reprint = useForm({ card_ids: [] as string[], cards: '', gutter: '' });

    let printable = $derived(cards.filter((card) => card.status !== 'rejected'));
    let allSelected = $derived(printable.length > 0 && reprint.card_ids.length === printable.length);
    let sheets = $derived([...new Set(cards.map((card) => card.sheet))]);

    function toggleAll() {
        reprint.card_ids = allSelected ? [] : printable.map((card) => card.public_id);
    }

    function setState(state: PrintState) {
        if (state !== 'discarded' || confirm('Biztosan elveted ezt a nyomtatást? A PDF-je végleg törlődik.')) {
            router.put(`/prints/${run.id}`, { state }, { preserveScroll: true });
        }
    }

    function submit(event: SubmitEvent) {
        event.preventDefault();
        reprint.post(`/prints/${run.id}/reprint`, { onSuccess: () => reprint.reset() });
    }
</script>

<AppLayout title={`${run.id}. nyomtatás`}>
    <p>
        <strong>{printStateLabels[run.state]}</strong>. {run.settings.cards} kártya, {run.settings.sheets} lap,
        {run.settings.printer} ({run.settings.paper}), {run.settings.design}
    </p>

    {#if !has_files}
        <p class="text-stone-700">Ennek a nyomtatásnak a PDF-je már nincs meg. A kártyáit újra kinyomtathatod.</p>
    {:else}
        <p class="max-w-2xl rounded border border-amber-300 bg-amber-50 px-4 py-2">
            A hátlapokon ott vannak a válaszok. Ha játszani is fogsz, ne nézz bele a PDF-be.
        </p>
        <SheetDownloads href={`/prints/${run.id}/files`} label="Kártyák" duplexMode={run.settings.duplex_mode} />
    {/if}

    {#if run.state === 'generated'}
        {#if has_files}
            <div class="max-w-2xl">
                <PrintInstructions duplexMode={run.settings.duplex_mode} paper={run.settings.paper} />
            </div>
        {/if}
        <section class="flex max-w-2xl flex-col gap-3 rounded border border-stone-200 bg-white p-4">
            <h2 class="font-semibold">Jól sikerült a nyomtatás?</h2>
            <p class="text-stone-700">
                A kártyák csak akkor számítanak kinyomtatottnak, ha itt megerősíted. Így később szűrhetsz azokra,
                amelyek még nem készültek el.
            </p>
            <div class="flex flex-wrap gap-3">
                <button class="button" type="button" onclick={() => setState('printed')}>Igen, kinyomtattam</button>
                <button class="button-secondary" type="button" onclick={() => setState('discarded')}>Elvetés</button>
            </div>
        </section>
    {:else if run.state === 'printed'}
        <button class="link self-start" type="button" onclick={() => setState('generated')}>
            Mégsem készült el, visszavonom
        </button>
    {/if}

    <form class="flex flex-col gap-3" onsubmit={submit}>
        <h2 class="text-lg font-semibold">Kártyák</h2>
        <p class="max-w-2xl text-stone-700">
            Ha egy lap vagy néhány kártya elromlott, jelöld ki őket, és készíts belőlük új PDF-et. Az új PDF a kártyák
            mostani szövegével, a mostani kártyamérettel és kalibrációval készül.
        </p>
        <div class="flex flex-wrap items-center gap-4">
            <label class="flex items-center gap-2">
                <input type="checkbox" checked={allSelected} onchange={toggleAll} />
                Az összes
            </label>
            <button class="button" disabled={reprint.processing || reprint.card_ids.length === 0}>
                {reprint.processing ? 'Készül…' : `Újranyomtatás (${reprint.card_ids.length})`}
            </button>
        </div>
        {#each [reprint.errors.cards, reprint.errors.gutter] as error, position (position)}
            {#if error}<p class="error whitespace-pre-line" role="alert">{error}</p>{/if}
        {/each}
        {#each sheets as sheet (sheet)}
            <h3 class="font-semibold">{sheet}. lap</h3>
            <ul class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
                {#each cards.filter((card) => card.sheet === sheet) as card (card.public_id)}
                    <li class="px-4 py-2">
                        <label class="flex gap-3">
                            <input
                                class="mt-1 self-start"
                                type="checkbox"
                                value={card.public_id}
                                disabled={card.status === 'rejected'}
                                bind:group={reprint.card_ids}
                            />
                            <span class="grow whitespace-pre-line">{card.question}</span>
                            {#if card.status === 'rejected'}
                                <span class="text-sm text-stone-600">{statusLabels[card.status]}</span>
                            {/if}
                        </label>
                    </li>
                {/each}
            </ul>
        {/each}
    </form>

    <div class="flex gap-4">
        <Link class="link" href="/prints">Előzmények</Link>
        <Link class="link" href="/prints/create">Másik nyomtatás</Link>
    </div>
</AppLayout>
