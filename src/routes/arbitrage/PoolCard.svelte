<script lang="ts">
    import Truncated from "$lib/components/ui/Truncated.svelte";

    let { assets, contract }: { assets?: [string, string]; contract: string; } = $props()

</script>

<div class="card preset-filled-surface-100-900 p-4">
    <Truncated text={contract} />
</div>

