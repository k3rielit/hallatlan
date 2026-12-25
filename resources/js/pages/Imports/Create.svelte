<script lang="ts">
    import { useForm } from '@inertiajs/svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';

    const form = useForm({ file: null as File | null, text: '', source: '' });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/imports');
    }
</script>

<AppLayout title="Importálás">
    <p class="max-w-2xl text-stone-700">
        Tölts fel egy CSV-t, vagy illeszd be az AI válaszát. A következő lépésben átnézheted, mi fog változni. A
        válaszok ott is rejtve maradnak.
    </p>
    <form class="flex max-w-2xl flex-col gap-4" onsubmit={submit}>
        <label class="flex flex-col items-start gap-1">
            <span class="font-semibold">CSV-fájl</span>
            <input
                class="file:mr-3 file:cursor-pointer file:rounded file:border file:border-stone-300 file:bg-white file:px-4 file:py-2 file:font-semibold"
                type="file"
                accept=".csv,.txt,text/csv,text/plain"
                onchange={(event) => (form.file = event.currentTarget.files?.[0] ?? null)}
            />
            {#if form.errors.file}<span class="error">{form.errors.file}</span>{/if}
        </label>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Vagy beillesztett szöveg</span>
            <textarea class="field font-mono text-sm" rows="6" disabled={form.file !== null} bind:value={form.text}
            ></textarea>
        </label>
        {#if form.errors.source}<p class="error" role="alert">{form.errors.source}</p>{/if}
        <button class="button self-start" disabled={form.processing || (!form.file && !form.text.trim())}>
            Előnézet
        </button>
    </form>
</AppLayout>
