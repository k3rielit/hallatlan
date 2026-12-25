<script lang="ts">
    interface Props {
        messages: string;
        accepted: boolean;
    }

    let { messages, accepted = $bindable() }: Props = $props();
</script>

<div class="flex flex-col gap-2 rounded border border-amber-300 bg-amber-50 px-4 py-3" role="alert">
    <p class="font-semibold">Lehet, hogy ez a kártya már megvan:</p>
    <p class="text-sm whitespace-pre-line">{messages}</p>
    <label class="flex items-center gap-2">
        <input type="checkbox" bind:checked={accepted} />
        Mégis mentem
    </label>
</div>
