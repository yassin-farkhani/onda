<script lang="ts">
  import Icon from "./Icon.svelte";

  let { value = $bindable("") }: { value?: string } = $props();
</script>

<form class="onda-search" role="search" action="/search" onsubmit={(e) => e.preventDefault()}>
  <label for="global-search" class="visually-hidden">Search songs, albums, artists</label>
  <Icon name="search" />
  <input id="global-search" type="search" placeholder="Search songs, albums, artists" autocomplete="off" spellcheck="false" bind:value />
</form>

<style>
  input::-webkit-search-cancel-button {
    appearance: none;
  }
</style>
