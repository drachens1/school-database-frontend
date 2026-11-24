<script lang="ts">
  import { redirect } from "@sveltejs/kit";
  import { databaseStore } from "../../store/databaseStore.svelte";
  import type { Table, TableGroup } from "../../types/tables";
  import { goto } from "$app/navigation";

    let table_groups = $state(databaseStore.tableGroups);

    const sidebarX = 100;
    const sidebarY = 50;

    function selectTable(table: Table, group: TableGroup) {
        databaseStore.selected_table = table;
        databaseStore.selected_table_group = group;
        goto('/table');
    }
</script>

<div class="tables">
    {#each table_groups as table_group}
        <div class="tables-background"
            style:--table-x={table_group.x}px
            style:--table-y={table_group.y}px
            style:--tables-background-width={table_group.w}px
            style:--tables-background-height={table_group.h}px
            style:--table-colour={table_group.colour}
        >
            <p class="center-row tables-header">{table_group.name}</p>
            {#each table_group.tables as table}
                <div class="tables-container">
                    <div class="table-container" 
                        style:--table-x={table.x+sidebarX}px 
                        style:--table-y={table.y+sidebarY}px
                        style:--table-colour={table_group.colour}
                        onclick={() => selectTable(table, table_group)}>

                        <div class="table-header">
                            <h3 class="center-row">
                                {table.name}
                            </h3>
                        </div>
                        <div class="table-body">

                        </div>
                    </div>
                </div>
            {/each}
        </div>
    {/each}
</div>
