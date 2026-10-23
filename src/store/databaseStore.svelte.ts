import type { Account } from "../types/accounts";
import type { Database } from "../types/database";
import type { Table } from "../types/tables";

export class DatabaseStore {
    databases = $state<Database[]>([]);
    tables = $state<Table[]>([{
        name: "Apple",
        x: 0,
        y: 50
    },{
        name: "Banana",
        x: 300,
        y: 20
    },{
        name: "Orange",
        x: 75,
        y: 300
    }]);
    selected_table = $state<Table | null>(null);
    current_account = $state<Account | null>(null);
    looking_at_account = $state<Account | null>({ name: "Bob", logs: [{ command:"ping;", time:"23:00" }, { command:"create table restuarant ( id INT PRIMARY KEY, cust_name VARCHAR );", time:"23:00" }] });
}

export const databaseStore = new DatabaseStore();

