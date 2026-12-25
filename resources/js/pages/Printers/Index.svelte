<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import AppLayout from '../../layouts/AppLayout.svelte';
    import { duplexLabels, type Printer } from '../../types';

    let { printers }: { printers: Printer[] } = $props();

    function destroy(printer: Printer) {
        if (confirm(`Biztosan törlöd ezt a nyomtatót: ${printer.name}? A kalibrációja is elvész.`)) {
            router.delete(`/printers/${printer.id}`);
        }
    }
</script>

<AppLayout title="Nyomtatók">
    <div class="flex flex-wrap gap-3">
        <Link class="button" href="/printers/create">Új nyomtató</Link>
        <Link class="button-secondary" href="/papers">Papírméretek</Link>
    </div>

    {#if printers.length === 0}
        <p class="text-stone-700">Még nincs nyomtató. Vegyél fel egyet, mielőtt kártyát nyomtatsz.</p>
    {:else}
        <ul class="flex flex-col divide-y divide-stone-200 rounded border border-stone-200 bg-white">
            {#each printers as printer (printer.id)}
                <li class="flex flex-wrap items-start justify-between gap-4 px-4 py-3">
                    <div class="flex flex-col gap-1">
                        <span class="font-semibold">{printer.name}</span>
                        <span class="text-sm text-stone-600">
                            {printer.paper}, {duplexLabels[printer.duplex_mode]}, margó: {printer.min_margin} mm
                        </span>
                        <span class="text-sm text-stone-600">
                            {#if printer.calibrated_at}
                                Kalibrálva: {new Date(printer.calibrated_at).toLocaleDateString('hu-HU')}, eltolás: x =
                                {printer.offset_x} mm, y = {printer.offset_y} mm
                            {:else}
                                Még nincs kalibrálva
                            {/if}
                        </span>
                    </div>
                    <div class="flex gap-4 text-sm">
                        <Link class="link" href={`/printers/${printer.id}/calibration`}>Kalibrálás és mintalap</Link>
                        <Link class="link" href={`/printers/${printer.id}/edit`}>Szerkesztés</Link>
                        <button class="link" type="button" onclick={() => destroy(printer)}>Törlés</button>
                    </div>
                </li>
            {/each}
        </ul>
    {/if}
</AppLayout>
