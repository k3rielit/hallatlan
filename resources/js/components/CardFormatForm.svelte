<script lang="ts">
    import { useForm } from '@inertiajs/svelte';
    import type { CardFormat } from '../types';

    let { format, unsaved = $bindable(false) }: { format: CardFormat; unsaved?: boolean } = $props();

    // The form starts from the props and takes the saved values over after each save.
    // svelte-ignore state_referenced_locally
    const form = useForm({ ...format });

    $effect(() => {
        unsaved =
            form.width !== format.width ||
            form.height !== format.height ||
            form.corner_radius !== format.corner_radius;
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.put('/card-format', {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                form.width = format.width;
                form.height = format.height;
                form.corner_radius = format.corner_radius;
            },
        });
    }
</script>

<form class="flex max-w-2xl flex-col gap-2 rounded border border-stone-200 bg-white p-4" onsubmit={submit}>
    <h2 class="font-semibold">Kártyaméret (mm)</h2>
    <div class="flex flex-wrap items-end gap-4">
        <label class="flex w-28 flex-col gap-1">
            <span>Szélesség</span>
            <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.width} />
        </label>
        <label class="flex w-28 flex-col gap-1">
            <span>Magasság</span>
            <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.height} />
        </label>
        <label class="flex w-28 flex-col gap-1">
            <span>Saroksugár</span>
            <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.corner_radius} />
        </label>
        <button class="button" disabled={form.processing || !unsaved}>Méret mentése</button>
    </div>
    {#each [form.errors.width, form.errors.height, form.errors.corner_radius] as error, position (position)}
        {#if error}<p class="error" role="alert">{error}</p>{/if}
    {/each}
    {#if unsaved}
        <p class="text-sm text-stone-600">Mentsd el a méretet, mielőtt PDF-et készítesz.</p>
    {/if}
</form>
