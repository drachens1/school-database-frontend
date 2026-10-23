<script lang="ts">
  import { databaseStore } from "../../store/databaseStore.svelte";
  import type { Account } from "../../types/accounts";

    let looking_at_account = $state<Account | null>(databaseStore.looking_at_account);
</script>

{#if looking_at_account}
    {#if looking_at_account.logs}
        <h1>{looking_at_account.name}</h1>
        {#each looking_at_account.logs as log}
            <div class="log">
            <span>{log.time}</span>
            <span>{log.command}</span>
            </div>
        {/each}

    {/if}
{/if}
