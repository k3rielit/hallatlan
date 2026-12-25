<script lang="ts">
    import { isManual, type DuplexMode } from '../types';

    let { duplexMode, paper }: { duplexMode: DuplexMode; paper: string } = $props();

    let edge = $derived(duplexMode.endsWith('long_edge') ? 'hosszú' : 'rövid');
</script>

<ol class="flex list-decimal flex-col gap-1 pl-5 text-stone-700">
    <li>
        Töltsd le a PDF-et, és ne a böngészőből nyomtasd: macOS-en a Megtekintés, Windowson az Adobe Acrobat Reader
        való erre.
    </li>
    <li>Papírméret: {paper}. Méretezés: 100% vagy „Tényleges méret”, ne „Oldalhoz igazítás”.</li>
    <li>Tájolás: álló, akkor is, ha a kártyák oldalt fekszenek a lapon.</li>
    {#if isManual(duplexMode)}
        <li>Kapcsold ki a kétoldalas nyomtatást, és nyomtasd ki az előlapokat.</li>
        <li>
            Fordítsd meg a köteget a {edge} éle mentén, tedd vissza a tálcába, majd nyomtasd ki a hátlapokat. Előbb egy
            lappal próbáld ki, merre kell visszatenni.
        </li>
    {:else}
        <li>Kapcsold be a kétoldalas nyomtatást, fordítás a {edge} él mentén.</li>
    {/if}
</ol>
