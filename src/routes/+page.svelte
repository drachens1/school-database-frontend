<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let visible = $state(false);
  let display = $state("");

  async function connect() {
    const res = await invoke<any>("connect_to_database");
    if (res) {
      visible = true;
      display = "Connected successfully"
    } else {
      display = res;
    }
  }
</script>

<main class="container">
  <h1>Welcome to my database</h1>
  {#if visible}
    <p>{display}</p>
  {/if}
  <button onclick={connect}>Connect</button>

</main>

<style>

</style>
