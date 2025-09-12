<script lang="ts">
    import type { PageProps } from './$types';
    import PoolCard from './PoolCard.svelte';

    let { data }: PageProps = $props();
    const tokenContracts = [
        "CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU", // usdc
        "CAZAQB3D7KSLSNOSQKYD2V4JP5V2Y3B4RDJZRLBFCCIXDCTE3WHSY3UE", // weth
        "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", // xlm
    ]

    const poolContracts = [
        "CDZXYZVRTETSEMFQN6VEGHHULQR22ILIBMZYMH2A4XOFMEXIA5UCWQFA", // xlm/weth
        "CCQBU2DO65S26PDNV43NEOWPWVALVVEJTMJ3GRFWFGVIZHJQ7HRPRVQW", // weth/usdc
        "CD4PBUEIP5DFIFIFOUYF6IWV4777EW3VJYXBI27JJ6CV73HDJ55MHOHE", // usdc/xlm
    ]
</script>

<h1 class="h1">Arbitrage</h1>
<p class="small">So you want to be an arbitrageur?!</p>

<p>The idea here is that we've got three relevant Soroswap pools that relate to the <code class="code">USDC</code>, <code class="code">wETH</code>, and <code class="code">XLM</code> tokens. The reserves and price are as follows:</p>

<div class="grid grid-cols-3 gap-4">
    {#each poolContracts as pool}
        <PoolCard contract={pool} />
    {/each}
</div>
