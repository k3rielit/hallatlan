<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Pagination from '../../components/Pagination.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { printStateLabels, type Paginator, type PrintRun } from '../../types';

    let { runs }: { runs: Paginator<PrintRun> } = $props();
</script>

<AppLayout title="Előzmények">
    {#if runs.data.length === 0}
        <p class="text-stone-700">Még nem készült nyomtatás.</p>
        <Link class="button self-start" href="/prints/create">Nyomtatás</Link>
    {:else}
        <ul class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
            {#each runs.data as run (run.id)}
                <li class="flex flex-wrap items-start justify-between gap-4 px-4 py-3">
                    <div class="flex flex-col gap-1">
                        <Link class="link self-start" href={`/prints/${run.id}`}>
                            {run.id}. nyomtatás, {new Date(run.created_at).toLocaleString('hu-HU', {
                                dateStyle: 'medium',
                                timeStyle: 'short',
                            })}
                        </Link>
                        <span class="text-sm text-stone-600">
                            {run.settings.cards} kártya, {run.settings.sheets} lap, {run.settings.printer}
                            ({run.settings.paper}), {run.settings.design}
                        </span>
                    </div>
                    <span class="text-sm font-semibold">{printStateLabels[run.state]}</span>
                </li>
            {/each}
        </ul>
        <Pagination links={runs.links} />
    {/if}
</AppLayout>
