<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';
    import DesignFaceForm from '../../components/DesignFaceForm.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { CardFormat, DesignFace, DesignOption } from '../../types';

    interface Props {
        design: DesignOption & { outlined: boolean };
        front: DesignFace;
        back: DesignFace;
        format: CardFormat;
    }

    let { design, front, back, format }: Props = $props();

    // The form starts from the props once and is not reset by later changes.
    // svelte-ignore state_referenced_locally
    const form = useForm({ name: design.name, outlined: design.outlined });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.put(`/designs/${design.id}`, { preserveScroll: true, preserveState: true });
    }
</script>

<AppLayout title={`Dizájn: ${design.name}`}>
    <form class="flex max-w-2xl flex-col gap-3" onsubmit={submit}>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Név</span>
            <input class="field" autocomplete="off" bind:value={form.name} />
            {#if form.errors.name}<span class="error">{form.errors.name}</span>{/if}
        </label>
        <label class="flex items-center gap-2">
            <input type="checkbox" bind:checked={form.outlined} />
            Vékony vonal a kártya szélén
        </label>
        <div class="flex items-center gap-4">
            <button class="button" disabled={form.processing}>Mentés</button>
            <Link class="link" href="/designs">Vissza a dizájnokhoz</Link>
        </div>
    </form>

    <section class="flex max-w-2xl flex-col gap-2">
        <h2 class="font-semibold">Saját kép készítése</h2>
        <p class="text-stone-700">
            A sablon {format.width}×{format.height} mm-es kártyához készült, körben 3 mm ráhagyással. A piros vonalnál
            vágod el a kártyát, a fontos részletek maradjanak a kék vonalon belül. Feltöltés előtt töröld a
            segédvonalakat.
        </p>
        <p class="text-stone-700">
            PNG-, JPG- és SVG-kép tölthető fel, legfeljebb 20 MB. Az SVG szövegeit alakítsd görbékké.
        </p>
        <div class="flex flex-wrap gap-3">
            <a class="button-secondary" href="/design-template/svg" download>Sablon (SVG)</a>
            <a class="button-secondary" href="/design-template/png" download>Sablon (PNG, 300 dpi)</a>
        </div>
    </section>

    <p class="text-sm text-stone-600">
        Az előnézeten a halvány sáv a ráhagyás, ezt levágod. A mintaszöveg kitalált, nem a te kártyáidról való.
    </p>
    <div class="grid items-start gap-6 md:grid-cols-2">
        <DesignFaceForm designId={design.id} side="front" face={front} outlined={form.outlined} />
        <DesignFaceForm designId={design.id} side="back" face={back} outlined={form.outlined} />
    </div>
</AppLayout>
