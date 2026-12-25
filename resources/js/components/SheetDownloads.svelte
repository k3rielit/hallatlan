<script lang="ts">
    import { isManual, type DuplexMode } from '../types';

    interface Props {
        href: string;
        label: string;
        duplexMode: DuplexMode;
        query?: string;
        disabled?: boolean;
    }

    let { href, label, duplexMode, query = '', disabled = false }: Props = $props();
</script>

<div class={['flex flex-wrap gap-3', disabled && 'pointer-events-none opacity-50']} inert={disabled}>
    {#if isManual(duplexMode)}
        <a class="button-secondary" href={`${href}/fronts${query}`} download>{label}: előlapok</a>
        <a class="button-secondary" href={`${href}/backs${query}`} download>{label}: hátlapok</a>
    {:else}
        <a class="button-secondary" href={`${href}/both${query}`} download>{label}</a>
    {/if}
</div>
