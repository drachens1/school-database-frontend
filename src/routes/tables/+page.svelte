<script lang="ts">
  import { redirect } from "@sveltejs/kit";
  import { databaseStore } from "../../store/databaseStore.svelte";
  import type { Table } from "../../types/tables";
  import { goto } from "$app/navigation";


    let tables = $state(databaseStore.tables);

    const sidebarX = 100;
    const sidebarY = 50;

    function selectTable(table: Table) {
        databaseStore.selected_table = table;
        goto('/table');
    }
</script>

<div class="tables">
    {#each tables as table}
        <div class="table-container" 
        style={`--table-x: ${table.x+sidebarX}px; --table-y: ${table.y+sidebarY}px;`}
          onclick={() => selectTable(table)}>
            <div class="table-header">
                <h2>
                    {table.name}
                </h2>
            </div>
            <div class="table-body">

            </div>
        </div>
    {/each}
</div>
