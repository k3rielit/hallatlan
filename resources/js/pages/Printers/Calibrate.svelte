<script lang="ts">
    import { useForm } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import CardFormatForm from '../../components/CardFormatForm.svelte';
    import PrintInstructions from '../../components/PrintInstructions.svelte';
    import SheetDownloads from '../../components/SheetDownloads.svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import type { CardFormat, DesignOption, Printer } from '../../types';

    interface Props {
        printer: Printer;
        format: CardFormat;
        cards_per_sheet: number;
        designs: DesignOption[];
        design_id: number;
    }

    let { printer, format, cards_per_sheet, designs, design_id }: Props = $props();

    let unsavedFormat = $state(false);

    let design = $state(untrack(() => design_id));

    const form = useForm({ x: '', y: '' });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post(`/printers/${printer.id}/calibration`, { onSuccess: () => form.reset() });
    }
</script>

<AppLayout title={`Kalibrálás: ${printer.name}`}>
    <section class="flex max-w-2xl flex-col gap-3">
        <h2 class="text-lg font-semibold">1. Nyomtasd ki a kalibrációs lapot</h2>
        <SheetDownloads
            href={`/printers/${printer.id}/calibration-sheet`}
            label="Kalibrációs lap"
            duplexMode={printer.duplex_mode}
        />
        <PrintInstructions duplexMode={printer.duplex_mode} paper={printer.paper} />
    </section>

    <section class="flex max-w-2xl flex-col gap-3">
        <h2 class="text-lg font-semibold">2. Mérd meg a vonalzókat</h2>
        <p class="text-stone-700">
            Mindkét vonalzónak pontosan 100 mm hosszúnak kell lennie. Ha nem az, a méretezés nem 100% volt: állítsd át,
            és nyomtasd ki újra.
        </p>
    </section>

    <form class="flex max-w-2xl flex-col gap-3" onsubmit={submit}>
        <h2 class="text-lg font-semibold">3. Olvasd le az eltérést</h2>
        <p class="text-stone-700">
            Tartsd a lapot fény felé úgy, hogy a HÁTLAP nézzen feléd, és a felirata olvasható legyen. Nézd meg a lap
            közepén, hol metszi az átlátszó kereszt a skálát. Jobbra és lefelé pozitív, balra és felfelé negatív.
        </p>
        <div class="flex gap-4">
            <label class="flex flex-col gap-1">
                <span class="font-semibold">x (mm)</span>
                <input class="field" autocomplete="off" placeholder="0,5" bind:value={form.x} />
                {#if form.errors.x}<span class="error">{form.errors.x}</span>{/if}
            </label>
            <label class="flex flex-col gap-1">
                <span class="font-semibold">y (mm)</span>
                <input class="field" autocomplete="off" placeholder="-1" bind:value={form.y} />
                {#if form.errors.y}<span class="error">{form.errors.y}</span>{/if}
            </label>
        </div>
        <p class="text-sm text-stone-600">
            Jelenlegi eltolás: x = {printer.offset_x} mm, y = {printer.offset_y} mm. A leolvasott érték ehhez adódik
            hozzá. Ha a kereszt pontosan középen van, írj be 0-t mindkét mezőbe.
        </p>
        <p class="text-sm text-stone-600">
            Ha a sarkokban mást olvasol le, mint középen, a nyomtató ferdén húzza be vagy kissé nyújtja a papírt. Ezt az
            eltolás nem javítja ki. Igazítsd meg a papírvezetőt, és próbáld újra.
        </p>
        <button class="button self-start" disabled={form.processing}>Eltolás mentése</button>
    </form>

    <section class="flex max-w-2xl flex-col gap-3">
        <h2 class="text-lg font-semibold">4. Ellenőrizd mintakártyákkal</h2>
        <p class="text-stone-700">
            A mintalapon kitalált kártyák vannak. Vágd ki őket: a két oldalon azonos számnak kell állnia, és a válasznak
            olvashatónak kell lennie, ha a kártyát oldalra fordítod, mint egy könyv lapját.
        </p>
        <CardFormatForm {format} bind:unsaved={unsavedFormat} />
        <p class="text-sm text-stone-600">Ebből a méretből {cards_per_sheet} kártya fér egy lapra.</p>
        <label class="flex flex-col gap-1">
            <span class="font-semibold">Dizájn</span>
            <select class="field" bind:value={design}>
                {#each designs as option (option.id)}
                    <option value={option.id}>{option.name}</option>
                {/each}
            </select>
        </label>
        <SheetDownloads
            href={`/printers/${printer.id}/sample-sheet`}
            query={`?design=${design}`}
            label="Mintalap"
            disabled={unsavedFormat}
            duplexMode={printer.duplex_mode}
        />
    </section>
</AppLayout>
