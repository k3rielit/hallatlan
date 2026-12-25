<script lang="ts">
    import { useForm } from '@inertiajs/svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';

    type Kind = 'create' | 'ask' | 'update' | 'skip' | 'unchanged' | 'error';

    interface Row {
        number: number;
        question: string | null;
        kind: Kind;
        details: string[];
    }

    let { import: importId, rows, fingerprint }: { import: string; rows: Row[]; fingerprint: string } = $props();

    const sections: { kind: Kind; title: string; collapsed: boolean }[] = [
        { kind: 'error', title: 'Hibás sorok, ezek kimaradnak', collapsed: false },
        { kind: 'ask', title: 'Lehetséges ismétlődések, jelöld be, amit mégis importálsz', collapsed: false },
        { kind: 'create', title: 'Új kártyák', collapsed: false },
        { kind: 'update', title: 'Módosuló kártyák', collapsed: false },
        { kind: 'skip', title: 'Már meglévő kérdések, ezek kimaradnak', collapsed: true },
        { kind: 'unchanged', title: 'Változatlan kártyák', collapsed: true },
    ];

    const form = useForm({ accepted: [] as number[] });

    let groups = $derived(
        sections
            .map((section) => ({ ...section, rows: rows.filter((row) => row.kind === section.kind) }))
            .filter((section) => section.rows.length > 0),
    );
    let changeCount = $derived(
        rows.filter((row) => row.kind === 'create' || row.kind === 'update').length + form.accepted.length,
    );

    function commit() {
        form.transform((data) => ({ ...data, fingerprint })).post(`/imports/${importId}/commit`);
    }
</script>

<AppLayout title="Import előnézete">
    <p class="text-stone-700">A sorszámok a fejlécet is számolják. A válaszok rejtve vannak.</p>

    {#each groups as group (group.kind)}
        <details class="rounded border border-stone-200 bg-white" open={!group.collapsed}>
            <summary class="cursor-pointer px-4 py-3 font-semibold">{group.title} ({group.rows.length})</summary>
            <ul class="flex flex-col divide-y divide-stone-200 border-t border-stone-200">
                {#each group.rows as row (row.number)}
                    <li class="flex gap-3 px-4 py-2">
                        <span class="w-12 shrink-0 text-sm text-stone-500">{row.number}. sor</span>
                        <div class="flex flex-col gap-1">
                            {#if row.kind === 'ask'}
                                <label class="flex items-start gap-2">
                                    <input class="mt-1" type="checkbox" value={row.number} bind:group={form.accepted} />
                                    <span class="whitespace-pre-line">{row.question}</span>
                                </label>
                            {:else if row.question}
                                <p class="whitespace-pre-line">{row.question}</p>
                            {/if}
                            {#each row.details as detail, position (position)}
                                <p class={row.kind === 'error' ? 'error' : 'text-sm text-stone-600'}>{detail}</p>
                            {/each}
                        </div>
                    </li>
                {/each}
            </ul>
        </details>
    {/each}

    <div class="flex items-center gap-4">
        <button class="button" type="button" disabled={changeCount === 0 || form.processing} onclick={commit}>
            Importálás ({changeCount} kártya)
        </button>
        <button
            class="button-secondary"
            type="button"
            disabled={form.processing}
            onclick={() => form.delete(`/imports/${importId}`)}
        >
            Elvetés
        </button>
    </div>
</AppLayout>
