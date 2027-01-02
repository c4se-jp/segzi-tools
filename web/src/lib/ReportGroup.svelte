<script lang="ts">
  let { title, items }: { title: string; items: string[] } = $props();
</script>

<section class="report-group">
  <h3>{title}</h3>
  {#if items.length}
    <ul>
      {#each items as item}
        <li>{item}</li>
      {/each}
    </ul>
  {:else}
    <p class="no-items">該當するものはありません。</p>
  {/if}
</section>
