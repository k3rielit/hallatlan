<script lang="ts">
    import { router, useForm } from '@inertiajs/svelte';
    import type { DesignFace } from '../types';

    interface Props {
        designId: number;
        side: 'front' | 'back';
        face: DesignFace;
        outlined: boolean;
    }

    let { designId, side, face, outlined }: Props = $props();

    // The form starts from the props once and keeps what the user types.
    // svelte-ignore state_referenced_locally
    const form = useForm({ ...face.settings });
    const upload = useForm({ artwork: null as File | null });

    let fileInput: HTMLInputElement;
    let longText = $state(false);
    let preview = $state<string | null>(null);
    let previewError = $state<string | null>(null);

    let unsaved = $derived(
        (Object.keys(face.settings) as (keyof DesignFace['settings'])[]).some(
            (name) => form[name] !== face.settings[name],
        ),
    );

    const margins = [
        { name: 'left', label: 'Bal' },
        { name: 'top', label: 'Felső' },
        { name: 'right', label: 'Jobb' },
        { name: 'bottom', label: 'Alsó' },
    ] as const;

    $effect(() => {
        const query = new URLSearchParams({
            ...form.data(),
            outlined: String(outlined),
            long_text: String(longText),
        });
        const url = `/designs/${designId}/preview/${side}?${query}`;
        // A new or removed picture has to redraw the preview too.
        void face;

        const cancel = new AbortController();
        const timer = setTimeout(() => void load(url, cancel.signal), 250);

        return () => {
            clearTimeout(timer);
            cancel.abort();
        };
    });

    $effect(() => () => {
        if (preview) {
            URL.revokeObjectURL(preview);
        }
    });

    async function load(url: string, signal: AbortSignal) {
        try {
            const response = await fetch(url, { signal });

            if (response.ok) {
                preview = URL.createObjectURL(await response.blob());
                previewError = null;
            } else {
                previewError =
                    response.status === 422 ? (await response.json()).message : 'Az előnézetet nem sikerült elkészíteni.';
            }
        } catch {
            if (!signal.aborted) {
                previewError = 'Az előnézetet nem sikerült elkészíteni.';
            }
        }
    }

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.put(`/designs/${designId}/faces/${side}`, { preserveScroll: true, preserveState: true });
    }

    function chooseArtwork(event: Event & { currentTarget: HTMLInputElement }) {
        upload.artwork = event.currentTarget.files?.[0] ?? null;

        if (upload.artwork) {
            upload.post(`/designs/${designId}/artwork/${side}`, {
                preserveScroll: true,
                preserveState: true,
                onFinish: () => (fileInput.value = ''),
            });
        }
    }

    function removeArtwork() {
        router.delete(`/designs/${designId}/artwork/${side}`, { preserveScroll: true, preserveState: true });
    }
</script>

<section class="flex flex-col gap-4 rounded border border-stone-200 bg-white p-4">
    <h2 class="text-lg font-semibold">{side === 'front' ? 'Előlap (kérdés)' : 'Hátlap (válasz)'}</h2>

    <div class="flex flex-col gap-2">
        {#if preview}
            <img
                class={['w-full border border-stone-200', previewError && 'opacity-40']}
                src={preview}
                alt={side === 'front' ? 'Az előlap előnézete' : 'A hátlap előnézete'}
            />
        {/if}
        {#if previewError}<p class="error" role="alert">{previewError}</p>{/if}
        <label class="flex items-center gap-2 text-sm">
            <input type="checkbox" bind:checked={longText} />
            Előnézet hosszú szöveggel
        </label>
    </div>

    <div class="flex flex-col gap-2">
        <label class="flex flex-col gap-1">
            <span class="font-semibold">{face.has_artwork ? 'Kép cseréje' : 'Kép feltöltése'}</span>
            <input
                bind:this={fileInput}
                class="field"
                type="file"
                accept=".png,.jpg,.jpeg,.svg"
                disabled={upload.processing}
                onchange={chooseArtwork}
            />
        </label>
        {#if upload.processing}<p class="text-sm text-stone-600">Feltöltés…</p>{/if}
        {#if upload.errors.artwork}<p class="error" role="alert">{upload.errors.artwork}</p>{/if}
        {#each face.warnings as warning (warning)}
            <p class="rounded border border-amber-300 bg-amber-50 px-3 py-2 text-sm">{warning}</p>
        {/each}
        {#if face.has_artwork}
            <button class="link self-start text-sm" type="button" onclick={removeArtwork}>Kép törlése</button>
        {/if}
    </div>

    <form class="flex flex-col gap-4" onsubmit={submit}>
        <div class="grid grid-cols-2 gap-4">
            <label class="flex flex-col gap-1">
                <span>Háttérszín</span>
                <input class="field h-10 p-1" type="color" bind:value={form.background} />
                {#if form.errors.background}<span class="error">{form.errors.background}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span>Szövegszín</span>
                <input class="field h-10 p-1" type="color" bind:value={form.text_color} />
                {#if form.errors.text_color}<span class="error">{form.errors.text_color}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span>Vízszintes igazítás</span>
                <select class="field" bind:value={form.align}>
                    <option value="left">Balra</option>
                    <option value="center">Középre</option>
                    <option value="right">Jobbra</option>
                </select>
            </label>
            <label class="flex flex-col gap-1">
                <span>Függőleges igazítás</span>
                <select class="field" bind:value={form.vertical_align}>
                    <option value="top">Fölülre</option>
                    <option value="middle">Középre</option>
                    <option value="bottom">Alulra</option>
                </select>
            </label>
            <label class="flex flex-col gap-1">
                <span>Legnagyobb betű (pont)</span>
                <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.max_size} />
                {#if form.errors.max_size}<span class="error">{form.errors.max_size}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span>Legkisebb betű (pont)</span>
                <input class="field" autocomplete="off" inputmode="decimal" bind:value={form.min_size} />
                {#if form.errors.min_size}<span class="error">{form.errors.min_size}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span>Betűvastagság</span>
                <select class="field" bind:value={form.weight}>
                    <option value="regular">Normál</option>
                    <option value="semibold">Félkövér</option>
                </select>
            </label>
        </div>
        <fieldset class="flex flex-col gap-2">
            <legend class="mb-1">A szöveg távolsága a kártya szélétől (mm)</legend>
            <div class="grid grid-cols-4 gap-2">
                {#each margins as { name, label } (name)}
                    <label class="flex flex-col gap-1">
                        <span class="text-sm">{label}</span>
                        <input class="field" autocomplete="off" inputmode="decimal" bind:value={form[name]} />
                    </label>
                {/each}
            </div>
            {#each margins as { name, label } (name)}
                {#if form.errors[name]}<p class="error">{label}: {form.errors[name]}</p>{/if}
            {/each}
        </fieldset>
        <div class="flex items-center gap-3">
            <button class="button" disabled={form.processing || !unsaved}>Oldal mentése</button>
            {#if unsaved}<span class="text-sm text-stone-600">Nem mentett módosítások</span>{/if}
        </div>
    </form>
</section>
