<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';
    import { duplexLabels, duplexModes, type DuplexMode, type Paper, type Printer } from '../types';

    let { papers, printer = null }: { papers: Paper[]; printer?: Printer | null } = $props();

    // The form starts from the props once and is not reset by later changes.
    // svelte-ignore state_referenced_locally
    const form = useForm({
        name: printer?.name ?? '',
        paper_size_id: printer?.paper_size_id ?? papers[0].id,
        duplex_mode: (printer?.duplex_mode ?? 'long_edge') as DuplexMode,
        min_margin: printer?.min_margin ?? '4,5',
    });

    let losesCalibration = $derived(
        printer !== null &&
            printer.calibrated_at !== null &&
            (printer.paper_size_id !== form.paper_size_id || printer.duplex_mode !== form.duplex_mode),
    );

    function submit(event: SubmitEvent) {
        event.preventDefault();

        if (printer) {
            form.put(`/printers/${printer.id}`);
        } else {
            form.post('/printers');
        }
    }
</script>

<form class="flex max-w-2xl flex-col gap-4" onsubmit={submit}>
    <label class="flex flex-col gap-1">
        <span class="font-semibold">Név</span>
        <input class="field" autocomplete="off" placeholder="Otthoni Xerox B225" bind:value={form.name} />
        {#if form.errors.name}<span class="error">{form.errors.name}</span>{/if}
    </label>
    <label class="flex flex-col gap-1">
        <span class="font-semibold">Papírméret</span>
        <select class="field" bind:value={form.paper_size_id}>
            {#each papers as paper (paper.id)}
                <option value={paper.id}>{paper.name}</option>
            {/each}
        </select>
        {#if form.errors.paper_size_id}<span class="error">{form.errors.paper_size_id}</span>{/if}
    </label>
    <label class="flex flex-col gap-1">
        <span class="font-semibold">Kétoldalas nyomtatás</span>
        <select class="field" bind:value={form.duplex_mode}>
            {#each duplexModes as mode (mode)}
                <option value={mode}>{duplexLabels[mode]}</option>
            {/each}
        </select>
        <span class="text-sm text-stone-600">
            Kézi módban külön PDF készül az előlapokról és a hátlapokról. Akkor válaszd, ha a vastag papírt a nyomtató
            nem tudja magától megfordítani.
        </span>
    </label>
    <label class="flex flex-col gap-1">
        <span class="font-semibold">Legkisebb margó (mm)</span>
        <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.min_margin} />
        <span class="text-sm text-stone-600">Ennél közelebb a papír széléhez a nyomtató nem tud nyomtatni.</span>
        {#if form.errors.min_margin}<span class="error">{form.errors.min_margin}</span>{/if}
    </label>
    {#if losesCalibration}
        <p class="rounded border border-amber-300 bg-amber-50 px-4 py-2" role="alert">
            Ha más papírt vagy fordítási módot választasz, a kalibráció törlődik.
        </p>
    {/if}
    <div class="flex items-center gap-4">
        <button class="button" disabled={form.processing}>Mentés</button>
        <Link class="link" href="/printers">Mégse</Link>
    </div>
</form>
