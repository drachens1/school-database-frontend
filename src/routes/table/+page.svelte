<script lang="ts">
  import { databaseStore } from "../../store/databaseStore.svelte";
    import type { TableGroup, Table } from "../../types/tables";

    let selected_group = $state<TableGroup | null>(databaseStore.selected_table_group)
    let selected_table = $state<Table | null>(databaseStore.selected_table)

    $effect(() => {
        const previous = document.body.style.backgroundColor;
        document.body.style.backgroundColor = `color-mix(in oklab, ${selected_group!.colour}, white 30%)`;

        return () => {
            document.body.style.backgroundColor = previous;
        };
    })
</script>

{#if selected_table && selected_group}
<div class="table-large">
    <div class="table-large-header"
    style:--table-colour={selected_group.colour}>
        <h2>
            {selected_table.name}
        </h2>
    </div>
    <div class="table-large-body"
    style:--table-colour={selected_group.colour}>
    
    </div>

</div>
{/if}