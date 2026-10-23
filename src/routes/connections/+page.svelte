<script lang="ts">
    import { databaseStore } from "../../store/databaseStore.svelte";

    let databases = $state(databaseStore.databases);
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
            <button class="database-card">
                <h3 class="center-row add">+</h3>
            </button>
        </div>
    </div>
</main>
