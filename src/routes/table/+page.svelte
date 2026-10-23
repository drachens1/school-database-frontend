<script lang="ts">
  import { databaseStore } from "../../store/databaseStore.svelte";
  import type { Table } from "../../types/tables";

    let selected_table = $state<Table | null>(databaseStore.selected_table)
</script>

{#if selected_table}
<div class="table-large">
    <div class="table-large-header">
        <h2>
            {selected_table.name}
        </h2>
    </div>
    <div class="table-large-body">
    
    </div>

</div>
{/if}