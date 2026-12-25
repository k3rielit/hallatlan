<script lang="ts">
    import type { Tag } from '../types';

    interface Props {
        value: string[];
        suggestions: Tag[];
    }

    let { value = $bindable(), suggestions }: Props = $props();

    let draft = $state('');

    function add() {
        const tag = draft.trim();

        if (tag && !value.some((existing) => existing.toLowerCase() === tag.toLowerCase())) {
            value = [...value, tag];
        }

        draft = '';
    }

    function addOnEnter(event: KeyboardEvent) {
        if (event.key === 'Enter') {
            event.preventDefault();
            add();
        }
    }
</script>

<div class="flex flex-col gap-2">
    {#if value.length}
        <ul class="flex flex-wrap gap-2">
            {#each value as tag (tag)}
                <li class="flex items-center gap-1 rounded bg-stone-200 px-2 py-1 text-sm">
                    {tag}
                    <button
                        class="cursor-pointer px-1"
                        type="button"
                        aria-label={`${tag} címke eltávolítása`}
                        onclick={() => (value = value.filter((other) => other !== tag))}>×</button
                    >
                </li>
            {/each}
        </ul>
    {/if}
    <input
        id="tags"
        class="field"
        list="known-tags"
        placeholder="Írd be a címkét, majd nyomj Entert"
        bind:value={draft}
        onkeydown={addOnEnter}
        onblur={add}
    />
    <datalist id="known-tags">
        {#each suggestions as tag (tag.id)}
            <option value={tag.name}></option>
        {/each}
    </datalist>
</div>
