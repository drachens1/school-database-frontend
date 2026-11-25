<script lang="ts">
    import { databaseStore } from "../../store/databaseStore.svelte";

    let databases = $state(databaseStore.databases);

    function openAddOverlay() {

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
    <div class="database-connect vertical">
        <h1 class="center-row">Connect new database</h1>
        <input class="center-row" placeholder="Url">
        <button class="center-row">Connect</button>
    </div>
</main>
