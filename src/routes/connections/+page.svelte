<script lang="ts">
    import { databaseStore } from "../../store/databaseStore.svelte";

    let databases = $state(databaseStore.databases);
    let showAdd = $state(false);

    function openAddOverlay() {
        showAdd = true;
    }

    function connect() {
        showAdd = false;
    }
</script>

<main>
    <h1 class="center-row">Databases</h1>
    <div class="database-grid-container">
        <div class="database-grid">
            {#each databases as database}
                <div class="database-card">
                    <h3>{database.name}</h3>
                    <span>{database.url}</span>
                </div>
            {/each}
            <button class="database-card"
                onclick={openAddOverlay}>
                <span class="center-row add">+</span>
            </button>
        </div>
    </div>
    {#if showAdd}
        <div class="database-connect vertical"
        role="dialog"
        aria-modal="true">
            <h1 class="center-row">Connect new database</h1>
            <input class="center-row" placeholder="Url">
            <button class="center-row" onclick={()=>connect()}>Connect</button>
        </div>
    {/if}
</main>
