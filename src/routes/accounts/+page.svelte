<script lang="ts">
  import { goto } from "$app/navigation";
  import { databaseStore } from "../../store/databaseStore.svelte";
  import type { Account } from "../../types/accounts";

  let accounts = $state<Account[]>(databaseStore.accounts)

    function selectAccount(account: Account) {
        databaseStore.looking_at_account = account;
        goto('/accountslogs');
    }
</script>

<main>
    <h1 class="center-row">Account Management</h1>
    <div class="profiles-grid-container">
        <div class="center-row">
            <h3>Users</h3>
            <button>Filter</button>
        </div>

        <div class="profiles-grid">
            {#each accounts as account}
                <div class="profile-card-container"
                    onclick={()=>selectAccount(account)}>
                    <div class="profile-card-circle"></div>
                    <div class="profile-card">
                        <span>
                            {account.name}
                        </span>
                    </div>
                </div>      
            {/each}
        </div>
    </div>
</main>
