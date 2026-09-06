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

  async function disconnect() {
    const res = await invoke<any>("disconnect_from_database");
    if (res) {
      visible = true;
      display = "Disconnected successfully"
    } else {
      display = res;
    }
  }

  async function ping() {
    const res = await invoke<any>("ping");
    if (res) {
      visible = true
    }
    display = res
  }
</script>

<main class="container">
  <h1>Welcome to my database</h1>
  {#if visible}
    <p>{display}</p>
  {/if}
  <button onclick={connect}>Connect</button>
  <button onclick={disconnect}>Disconnect</button>
  <button onclick={ping}>Ping</button>
</main>

<style>

</style>
